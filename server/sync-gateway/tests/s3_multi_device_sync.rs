use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::sync::{Arc, Mutex};

use axum::{
    body::Bytes,
    extract::{Path, Query, Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use pingu_contacts::{create as create_contact, ContactInput};
use pingu_database::{init_db, Ctx};
use pingu_files::{
    base64_encode, get_file as get_document_file, save_file as save_document_file,
    SaveDocumentFileInput,
};
use pingu_foundation::{new_id, RoundingMode, RoundingTarget};
use pingu_quotations::{
    create as create_quotation, create_category, get as get_quotation, save as save_quotation,
    QuotationDraft, QuotationMaterialDraft,
};
use pingu_sales::{add_payment, create_from_quotation, get as get_sale};
use pingu_sync::{
    download_document_file_now, enqueue_full_workspace, get_sync_config,
    join_cloud_workspace_with_input, list_open_conflicts, list_s3_workspaces,
    rename_current_device, resolve_conflict, s3::compute_sigv4_headers, sync_now,
    test_connection_with_input, update_sync_config, JoinWorkspaceInput, TestSyncConnectionInput,
    UpdateSyncConfigInput,
};
use serde::Deserialize;

struct MockS3State {
    bucket: String,
    region: String,
    access_key: String,
    secret_key: String,
    objects: Mutex<BTreeMap<String, Vec<u8>>>,
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    #[serde(rename = "list-type")]
    list_type: Option<String>,
    prefix: Option<String>,
    #[serde(rename = "continuation-token")]
    continuation_token: Option<String>,
    #[serde(rename = "max-keys")]
    max_keys: Option<usize>,
}

fn s3_xml_error(status: StatusCode, code: &str, msg: &str) -> Response {
    let body = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Error><Code>{code}</Code><Message>{msg}</Message></Error>"
    );
    (status, [("content-type", "application/xml")], body).into_response()
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn verify_sigv4(
    state: &MockS3State,
    method: &str,
    uri: &str,
    headers: &axum::http::HeaderMap,
    body: &[u8],
) -> Result<(), Response> {
    let host = headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| s3_xml_error(StatusCode::BAD_REQUEST, "InvalidRequest", "Missing Host"))?;
    let amz_date = headers
        .get("x-amz-date")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| s3_xml_error(StatusCode::FORBIDDEN, "AccessDenied", "Missing x-amz-date"))?;
    let auth = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            s3_xml_error(StatusCode::FORBIDDEN, "AccessDenied", "Missing Authorization")
        })?;
    if amz_date.len() < 8 {
        return Err(s3_xml_error(
            StatusCode::FORBIDDEN,
            "AccessDenied",
            "Malformed x-amz-date",
        ));
    }

    let url = reqwest::Url::parse(&format!("http://{host}{uri}"))
        .map_err(|_| s3_xml_error(StatusCode::BAD_REQUEST, "InvalidURI", "Bad URI"))?;
    let expected = compute_sigv4_headers(
        method,
        &url,
        &state.region,
        &state.access_key,
        &state.secret_key,
        body,
        amz_date,
        &amz_date[..8],
    )
    .map_err(|_| s3_xml_error(StatusCode::INTERNAL_SERVER_ERROR, "InternalError", "Sig err"))?;

    if auth != expected.authorization {
        return Err(s3_xml_error(
            StatusCode::FORBIDDEN,
            "SignatureDoesNotMatch",
            "The request signature we calculated does not match the signature you provided.",
        ));
    }
    Ok(())
}

async fn s3_bucket_list_handler(
    State(state): State<Arc<MockS3State>>,
    Path(bucket): Path<String>,
    Query(q): Query<ListQuery>,
    req: Request,
) -> Response {
    let uri = req.uri().to_string();
    let headers = req.headers().clone();
    if let Err(resp) = verify_sigv4(&state, "GET", &uri, &headers, b"") {
        return resp;
    }
    if bucket != state.bucket {
        return s3_xml_error(StatusCode::NOT_FOUND, "NoSuchBucket", "Bucket not found");
    }
    if q.list_type.as_deref() != Some("2") {
        return s3_xml_error(StatusCode::BAD_REQUEST, "InvalidRequest", "Expected list-type=2");
    }

    let prefix = q.prefix.unwrap_or_default();
    let offset: usize = q
        .continuation_token
        .as_deref()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    // Keep page size small (2) to exercise ListObjectsV2 pagination automatically
    let limit = q.max_keys.unwrap_or(1000).min(2);

    let objects = state.objects.lock().unwrap();
    let matched: Vec<(&String, usize)> = objects
        .iter()
        .filter(|(k, _)| k.starts_with(&prefix))
        .map(|(k, v)| (k, v.len()))
        .collect();

    let total = matched.len();
    let slice: Vec<_> = matched.into_iter().skip(offset).take(limit).collect();
    let next_offset = offset + slice.len();
    let is_truncated = next_offset < total;

    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><ListBucketResult xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\">",
    );
    xml.push_str(&format!("<Name>{}</Name>", xml_escape(&bucket)));
    xml.push_str(&format!("<Prefix>{}</Prefix>", xml_escape(&prefix)));
    xml.push_str(&format!(
        "<IsTruncated>{}</IsTruncated>",
        if is_truncated { "true" } else { "false" }
    ));
    if is_truncated {
        xml.push_str(&format!(
            "<NextContinuationToken>{next_offset}</NextContinuationToken>"
        ));
    }
    for (k, size) in slice {
        xml.push_str(&format!(
            "<Contents><Key>{}</Key><Size>{size}</Size></Contents>",
            xml_escape(k)
        ));
    }
    xml.push_str("</ListBucketResult>");

    (StatusCode::OK, [("content-type", "application/xml")], xml).into_response()
}

async fn s3_get_object_handler(
    State(state): State<Arc<MockS3State>>,
    Path((bucket, key)): Path<(String, String)>,
    req: Request,
) -> Response {
    let uri = req.uri().to_string();
    let headers = req.headers().clone();
    if let Err(resp) = verify_sigv4(&state, "GET", &uri, &headers, b"") {
        return resp;
    }
    if bucket != state.bucket {
        return s3_xml_error(StatusCode::NOT_FOUND, "NoSuchBucket", "Bucket not found");
    }

    let objects = state.objects.lock().unwrap();
    match objects.get(&key) {
        Some(bytes) => (StatusCode::OK, bytes.clone()).into_response(),
        None => s3_xml_error(StatusCode::NOT_FOUND, "NoSuchKey", "Key does not exist"),
    }
}

async fn s3_put_object_handler(
    State(state): State<Arc<MockS3State>>,
    Path((bucket, key)): Path<(String, String)>,
    headers: axum::http::HeaderMap,
    uri: axum::http::Uri,
    body: Bytes,
) -> Response {
    let uri_str = uri.to_string();
    if let Err(resp) = verify_sigv4(&state, "PUT", &uri_str, &headers, &body) {
        return resp;
    }
    if bucket != state.bucket {
        return s3_xml_error(StatusCode::NOT_FOUND, "NoSuchBucket", "Bucket not found");
    }

    state.objects.lock().unwrap().insert(key, body.to_vec());
    StatusCode::OK.into_response()
}

#[tokio::test]
async fn two_named_devices_sync_via_s3_bucket_folder() {
    let temp_root = std::env::temp_dir().join(format!("pingu-s3-e2e-{}", new_id()));
    let dev1_dir = temp_root.join("dev1");
    let dev2_dir = temp_root.join("dev2");
    fs::create_dir_all(&dev1_dir).unwrap();
    fs::create_dir_all(&dev2_dir).unwrap();

    let bucket = "mi-bucket-pingu";
    let region = "auto";
    let prefix = "mi-carpeta-erp/sync";
    let access_key = "AKIA_PINGU_TEST";
    let secret_key = "SECRET_PINGU_KEY_12345";

    let s3_state = Arc::new(MockS3State {
        bucket: bucket.to_string(),
        region: region.to_string(),
        access_key: access_key.to_string(),
        secret_key: secret_key.to_string(),
        objects: Mutex::new(BTreeMap::new()),
    });

    let app = Router::new()
        .route("/{bucket}", get(s3_bucket_list_handler))
        .route(
            "/{bucket}/{*key}",
            get(s3_get_object_handler).put(s3_put_object_handler),
        )
        .with_state(Arc::clone(&s3_state));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let endpoint = format!("http://{addr}");
    let http = reqwest::Client::new();

    // Wrong Secret Key must be rejected by SigV4 check
    assert!(test_connection_with_input(
        &http,
        TestSyncConnectionInput {
            sync_provider: Some("s3".into()),
            cloud_endpoint: Some(endpoint.clone()),
            sync_token: None,
            s3_bucket: Some(bucket.into()),
            s3_region: Some(region.into()),
            s3_prefix: Some(prefix.into()),
            s3_access_key: Some(access_key.into()),
            s3_secret_key: Some("WRONG_SECRET".into()),
        },
    )
    .await
    .is_err());

    // Valid S3 credentials + bucket name + special folder must succeed
    test_connection_with_input(
        &http,
        TestSyncConnectionInput {
            sync_provider: Some("s3".into()),
            cloud_endpoint: Some(endpoint.clone()),
            sync_token: None,
            s3_bucket: Some(bucket.into()),
            s3_region: Some(region.into()),
            s3_prefix: Some(format!("/{prefix}/")),
            s3_access_key: Some(access_key.into()),
            s3_secret_key: Some(secret_key.into()),
        },
    )
    .await
    .unwrap();

    // --- Device 1: PC Taller ---
    let (conn1, ctx1) = init_db(dev1_dir.join("pingu.db")).unwrap();
    let att1 = dev1_dir.join("attachments");
    let files1 = dev1_dir.join("project_files");
    fs::create_dir_all(&att1).unwrap();
    fs::create_dir_all(&files1).unwrap();
    let conn1 = Mutex::new(conn1);
    let ctx1_mutex = Mutex::new(ctx1.clone());

    let fake_webp = b"RIFFdemoS3WEBP9988";
    fs::write(att1.join("s3_sample.webp"), fake_webp).unwrap();
    let sample_stl = b"solid pingu_support\nendsolid pingu_support\n";

    let (cat1_id, q1_id, sale1_id, docfile1_id) = {
        let mut c = conn1.lock().unwrap();
        let tx = c.transaction().unwrap();
        rename_current_device(&tx, &ctx1, "PC Taller").unwrap();
        update_sync_config(
            &tx,
            &ctx1,
            UpdateSyncConfigInput {
                sync_mode: "hybrid_cloud".into(),
                sync_provider: Some("s3".into()),
                cloud_endpoint: Some(endpoint.clone()),
                sync_token: None,
                keep_existing_token: Some(true),
                s3_bucket: Some(bucket.into()),
                s3_region: Some(region.into()),
                s3_prefix: Some(prefix.into()),
                s3_access_key: Some(access_key.into()),
                s3_secret_key: Some(secret_key.into()),
                keep_existing_s3_secret: None,
                auto_sync_interval_secs: Some(30),
            },
        )
        .unwrap();

        let contact = create_contact(
            &tx,
            &ctx1,
            ContactInput {
                contact_type: "customer".into(),
                icon: Some("🏢".into()),
                display_name: "Cliente Bucket S3".into(),
                legal_name: None,
                tax_id: None,
                tax_regime: None,
                email: None,
                phone: Some("5511223344".into()),
                address: None,
                notes: None,
                is_active: Some(true),
            },
        )
        .unwrap();

        let cat = create_category(&tx, &ctx1, "Impresion 3D S3", Some("quotation")).unwrap();

        let q = create_quotation(&tx, &ctx1, "production", Some(&contact.contact.id)).unwrap();
        let saved_q = save_quotation(
            &tx,
            &ctx1,
            QuotationDraft {
                id: q.id.clone(),
                quotation_type: "production".into(),
                icon: Some("🪙".into()),
                title: "Medallas S3".into(),
                description: Some("Sync directo S3".into()),
                contact_id: Some(contact.contact.id.clone()),
                category_id: Some(cat.id.clone()),
                is_template: false,
                status: "ready".into(),
                batch_qty_scaled: 10_000,
                batch_unit_label: "pieza".into(),
                profit_margin_bps: 10_000,
                tax_rate_bps: 1600,
                rounding_mode: RoundingMode::Ceil,
                rounding_step_scaled: 50_000,
                rounding_target: RoundingTarget::WithTax,
                valid_until: None,
                terms_and_notes: None,
                internal_notes: None,
                image_path: Some("attachments/s3_sample.webp".into()),
                product_lines: vec![],
                materials: vec![QuotationMaterialDraft {
                    id: None,
                    catalog_item_id: None,
                    name_snapshot: "PLA".into(),
                    usage_unit_id: "g".into(),
                    qty_used_scaled: 100_000,
                    waste_bps: 500,
                    unit_cost_in_usage_unit_scaled: 2990,
                }],
                supplies: vec![],
                labor_lines: vec![],
                machine_lines: vec![],
                external_services: vec![],
            },
        )
        .unwrap();

        let docfile = save_document_file(
            &tx,
            &ctx1,
            &files1,
            SaveDocumentFileInput {
                module_code: "quotations".into(),
                document_id: saved_q.id.clone(),
                relative_folder: Some("modelos/v1".into()),
                file_name: "soporte.stl".into(),
                mime_type: None,
                bytes_base64: base64_encode(sample_stl),
                notes: Some("Archivo CAD de prueba".into()),
            },
        )
        .unwrap();

        let s =
            create_from_quotation(&tx, &ctx1, &saved_q.id, 10_000, Some(&contact.contact.id))
                .unwrap();
        enqueue_full_workspace(&tx, &ctx1).unwrap();
        tx.commit().unwrap();
        (cat.id, saved_q.id, s.id, docfile.id)
    };

    let report1 = sync_now(&http, &conn1, &ctx1_mutex, &att1).await.unwrap();
    assert!(report1.pushed >= 4);
    assert_eq!(report1.blobs_uploaded, 2);

    // Every stored key inside the bucket MUST live under `{prefix}/workspaces/{workspace_id}/`
    // and project files must follow the organized folder hierarchy in `files/Cotizaciones/...`
    {
        let objects = s3_state.objects.lock().unwrap();
        assert!(!objects.is_empty());
        let expected_base = format!("{prefix}/workspaces/{}/", ctx1.workspace_id);
        for key in objects.keys() {
            assert!(
                key.starts_with(&expected_base),
                "Key '{key}' escaped special folder '{expected_base}'"
            );
        }
        let expected_file_suffix = "/files/Cotizaciones/Produccion/Impresion 3D S3/Cliente Bucket S3/";
        assert!(
            objects.keys().any(|k| k.contains(expected_file_suffix) && k.ends_with("/modelos/v1/soporte.stl")),
            "Missing organized S3 project file key in {:?}",
            objects.keys().collect::<Vec<_>>()
        );
    }

    {
        let c1 = conn1.lock().unwrap();
        let f_on_1 = get_document_file(&c1, &ctx1, &files1, &docfile1_id).unwrap();
        assert_eq!(f_on_1.transfer_status, "synced");
    }

    // Verify workspace discovery for Quick-Start onboarding in S3 bucket
    let discovered = list_s3_workspaces(
        &http,
        TestSyncConnectionInput {
            sync_provider: Some("s3".into()),
            cloud_endpoint: Some(endpoint.clone()),
            sync_token: None,
            s3_bucket: Some(bucket.into()),
            s3_region: Some(region.into()),
            s3_prefix: Some(prefix.into()),
            s3_access_key: Some(access_key.into()),
            s3_secret_key: Some(secret_key.into()),
        },
    )
    .await
    .unwrap();
    assert_eq!(discovered.len(), 1);
    assert_eq!(discovered[0].workspace_id, ctx1.workspace_id);
    assert_eq!(discovered[0].device_count, 1);

    // --- Device 2: Laptop Oficina joins via Workspace ID + Bucket folder ---
    let (conn2, ctx2_initial) = init_db(dev2_dir.join("pingu.db")).unwrap();
    let att2 = dev2_dir.join("attachments");
    let files2 = dev2_dir.join("project_files");
    fs::create_dir_all(&att2).unwrap();
    fs::create_dir_all(&files2).unwrap();
    let conn2 = Mutex::new(conn2);
    let ctx2_mutex = Mutex::new(ctx2_initial.clone());

    {
        let mut c = conn2.lock().unwrap();
        let tx = c.transaction().unwrap();
        rename_current_device(&tx, &ctx2_initial, "Laptop Oficina").unwrap();
        tx.commit().unwrap();
    }

    let join_report = join_cloud_workspace_with_input(
        &http,
        &conn2,
        &ctx2_mutex,
        &att2,
        JoinWorkspaceInput {
            target_workspace_id: ctx1.workspace_id.clone(),
            sync_provider: Some("s3".into()),
            cloud_endpoint: endpoint.clone(),
            sync_token: None,
            s3_bucket: Some(bucket.into()),
            s3_region: Some(region.into()),
            s3_prefix: Some(prefix.into()),
            s3_access_key: Some(access_key.into()),
            s3_secret_key: Some(secret_key.into()),
            auto_sync_interval_secs: Some(30),
        },
    )
    .await
    .unwrap();
    assert!(join_report.pulled >= 3);
    assert_eq!(join_report.blobs_downloaded, 1);
    assert_eq!(fs::read(att2.join("s3_sample.webp")).unwrap(), fake_webp);

    let ctx2: Ctx = ctx2_mutex.lock().unwrap().clone();
    assert_eq!(ctx2.workspace_id, ctx1.workspace_id);

    {
        let c2 = conn2.lock().unwrap();
        let onboarding_flag: i64 = c2
            .query_row(
                "SELECT onboarding_completed FROM workspaces WHERE id = ?1",
                [&ctx2.workspace_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(onboarding_flag, 1);

        let cfg2 = get_sync_config(&c2, &ctx2).unwrap();
        assert_eq!(cfg2.sync_provider, "s3");
        assert_eq!(cfg2.s3_bucket.as_deref(), Some(bucket));
        assert_eq!(cfg2.s3_prefix, prefix);
        assert_eq!(cfg2.current_device.name, "Laptop Oficina");
        assert_eq!(cfg2.current_device.short_code, "D02");
        assert_eq!(cfg2.devices.len(), 2);
        assert!(cfg2
            .devices
            .iter()
            .any(|d| d.name == "PC Taller" && d.short_code == "D01"));

        let q_on_2 = get_quotation(&c2, &ctx2, &q1_id).unwrap();
        assert_eq!(q_on_2.title, "Medallas S3");
        assert_eq!(q_on_2.category_id.as_deref(), Some(cat1_id.as_str()));
        assert_eq!(q_on_2.category_name.as_deref(), Some("Impresion 3D S3"));
        let s_on_2 = get_sale(&c2, &ctx2, &sale1_id).unwrap();
        assert_eq!(
            s_on_2.image_path.as_deref(),
            Some("attachments/s3_sample.webp")
        );

        let f_on_2 = get_document_file(&c2, &ctx2, &files2, &docfile1_id).unwrap();
        assert_eq!(f_on_2.transfer_status, "pending_download");
        assert!(!f_on_2.local_exists);
        assert_eq!(f_on_2.category_name.as_deref(), Some("Impresion 3D S3"));
    }

    // Device 2 downloads the project file on demand from S3
    let downloaded_path = download_document_file_now(
        &http,
        &conn2,
        &ctx2_mutex,
        &files2,
        &docfile1_id,
    )
    .await
    .unwrap();
    assert_eq!(fs::read(&downloaded_path).unwrap(), sample_stl);
    {
        let c2 = conn2.lock().unwrap();
        let f_after = get_document_file(&c2, &ctx2, &files2, &docfile1_id).unwrap();
        assert_eq!(f_after.transfer_status, "synced");
        assert!(f_after.local_exists);
    }

    // Device 2 creates its own quote (COT-D02-) and payment, pushes to bucket
    let q2_id = {
        let mut c = conn2.lock().unwrap();
        let tx = c.transaction().unwrap();
        let q2 = create_quotation(&tx, &ctx2, "service", None).unwrap();
        assert!(q2.folio.starts_with("COT-D02-"));
        let q2 = save_quotation(
            &tx,
            &ctx2,
            QuotationDraft {
                id: q2.id.clone(),
                quotation_type: "service".into(),
                icon: Some("🛠️".into()),
                title: "Servicio Desde Bucket".into(),
                description: None,
                contact_id: None,
                category_id: None,
                is_template: false,
                status: "ready".into(),
                batch_qty_scaled: 10_000,
                batch_unit_label: "servicio".into(),
                profit_margin_bps: 10_000,
                tax_rate_bps: 1600,
                rounding_mode: RoundingMode::None,
                rounding_step_scaled: 10_000,
                rounding_target: RoundingTarget::WithTax,
                valid_until: None,
                terms_and_notes: None,
                internal_notes: None,
                image_path: None,
                product_lines: vec![],
                materials: vec![],
                supplies: vec![],
                labor_lines: vec![],
                machine_lines: vec![],
                external_services: vec![],
            },
        )
        .unwrap();
        add_payment(
            &tx,
            &ctx2,
            &sale1_id,
            400_000,
            "transfer",
            Some("SPEI-S3"),
            None,
        )
        .unwrap();
        tx.commit().unwrap();
        q2.id
    };

    sync_now(&http, &conn2, &ctx2_mutex, &att2).await.unwrap();
    sync_now(&http, &conn1, &ctx1_mutex, &att1).await.unwrap();

    {
        let c1 = conn1.lock().unwrap();
        let q2_on_1 = get_quotation(&c1, &ctx1, &q2_id).unwrap();
        assert_eq!(q2_on_1.title, "Servicio Desde Bucket");
        let s_on_1 = get_sale(&c1, &ctx1, &sale1_id).unwrap();
        assert_eq!(s_on_1.paid_total_scaled, 400_000);
        assert_eq!(s_on_1.payments.len(), 1);
    }

    // Concurrent offline edit -> conflict detection & resolution via S3 bucket
    {
        let mut c1 = conn1.lock().unwrap();
        let tx = c1.transaction().unwrap();
        let cur = get_quotation(&tx, &ctx1, &q1_id).unwrap();
        save_quotation(
            &tx,
            &ctx1,
            QuotationDraft {
                id: cur.id,
                quotation_type: cur.quotation_type,
                icon: Some(cur.icon),
                title: "Medallas (Edit PC Taller)".into(),
                description: cur.description,
                contact_id: cur.contact_id,
                category_id: cur.category_id,
                is_template: cur.is_template,
                status: cur.status,
                batch_qty_scaled: cur.batch_qty_scaled,
                batch_unit_label: cur.batch_unit_label,
                profit_margin_bps: cur.profit_margin_bps,
                tax_rate_bps: cur.tax_rate_bps,
                rounding_mode: cur.rounding_mode,
                rounding_step_scaled: cur.rounding_step_scaled,
                rounding_target: cur.rounding_target,
                valid_until: cur.valid_until,
                terms_and_notes: cur.terms_and_notes,
                internal_notes: cur.internal_notes,
                image_path: cur.image_path,
                product_lines: vec![],
                materials: vec![],
                supplies: vec![],
                labor_lines: vec![],
                machine_lines: vec![],
                external_services: vec![],
            },
        )
        .unwrap();
        tx.commit().unwrap();
    }
    {
        let mut c2 = conn2.lock().unwrap();
        let tx = c2.transaction().unwrap();
        let cur = get_quotation(&tx, &ctx2, &q1_id).unwrap();
        save_quotation(
            &tx,
            &ctx2,
            QuotationDraft {
                id: cur.id,
                quotation_type: cur.quotation_type,
                icon: Some(cur.icon),
                title: "Medallas (Edit Laptop)".into(),
                description: cur.description,
                contact_id: cur.contact_id,
                category_id: cur.category_id,
                is_template: cur.is_template,
                status: cur.status,
                batch_qty_scaled: cur.batch_qty_scaled,
                batch_unit_label: cur.batch_unit_label,
                profit_margin_bps: cur.profit_margin_bps,
                tax_rate_bps: cur.tax_rate_bps,
                rounding_mode: cur.rounding_mode,
                rounding_step_scaled: cur.rounding_step_scaled,
                rounding_target: cur.rounding_target,
                valid_until: cur.valid_until,
                terms_and_notes: cur.terms_and_notes,
                internal_notes: cur.internal_notes,
                image_path: cur.image_path,
                product_lines: vec![],
                materials: vec![],
                supplies: vec![],
                labor_lines: vec![],
                machine_lines: vec![],
                external_services: vec![],
            },
        )
        .unwrap();
        tx.commit().unwrap();
    }

    let _unused: HashMap<String, String> = HashMap::new();
    sync_now(&http, &conn1, &ctx1_mutex, &att1).await.unwrap();
    let conflict_report = sync_now(&http, &conn2, &ctx2_mutex, &att2).await.unwrap();
    assert_eq!(conflict_report.conflicts, 1);

    {
        let mut c2 = conn2.lock().unwrap();
        let conflicts = list_open_conflicts(&c2, &ctx2).unwrap();
        assert_eq!(conflicts.len(), 1);
        assert!(conflicts[0].conflict_reason.contains("PC Taller"));

        let tx = c2.transaction().unwrap();
        resolve_conflict(&tx, &ctx2, &conflicts[0].id, "remote").unwrap();
        tx.commit().unwrap();

        assert_eq!(list_open_conflicts(&c2, &ctx2).unwrap().len(), 0);
        let resolved_q = get_quotation(&c2, &ctx2, &q1_id).unwrap();
        assert_eq!(resolved_q.title, "Medallas (Edit PC Taller)");
    }

    let _ = fs::remove_dir_all(&temp_root);
}
