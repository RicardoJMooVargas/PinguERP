use std::fs;
use std::sync::{Arc, Mutex};

use pingu_contacts::{create as create_contact, ContactInput};
use pingu_database::{init_db, Ctx};
use pingu_foundation::{new_id, RoundingMode, RoundingTarget};
use pingu_quotations::{
    create as create_quotation, get as get_quotation, save as save_quotation,
    QuotationDraft, QuotationMaterialDraft,
};
use pingu_sales::{add_payment, create_from_quotation, get as get_sale};
use pingu_sync::{
    enqueue_full_workspace, get_sync_config, join_cloud_workspace, list_open_conflicts,
    rename_current_device, resolve_conflict, sync_now, test_connection, update_sync_config,
    UpdateSyncConfigInput,
};
use pingu_sync_gateway::{build_router, storage::GatewayState};

#[tokio::test]
async fn two_named_devices_sync_quotes_sales_blobs_and_conflicts() {
    let temp_root = std::env::temp_dir().join(format!("pingu-sync-e2e-{}", new_id()));
    let gw_blobs = temp_root.join("gw-blobs");
    let dev1_dir = temp_root.join("dev1");
    let dev2_dir = temp_root.join("dev2");
    fs::create_dir_all(&dev1_dir).unwrap();
    fs::create_dir_all(&dev2_dir).unwrap();

    let token = "test-secret-token";
    let gw_state = Arc::new(
        GatewayState::open_in_memory(&gw_blobs, Some(token.to_string())).unwrap(),
    );
    let app = build_router(gw_state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let endpoint = format!("http://{addr}");
    let http = reqwest::Client::new();

    // Verify bearer token check
    assert!(test_connection(&http, &endpoint, Some("wrong-token")).await.is_err());
    test_connection(&http, &endpoint, Some(token)).await.unwrap();

    // --- Device 1: PC Taller ---
    let (conn1, ctx1) = init_db(dev1_dir.join("pingu.db")).unwrap();
    let att1 = dev1_dir.join("attachments");
    fs::create_dir_all(&att1).unwrap();
    let conn1 = Mutex::new(conn1);
    let ctx1_mutex = Mutex::new(ctx1.clone());

    let fake_webp = b"RIFFdemoWEBPbytes123456";
    fs::write(att1.join("sample_test.webp"), fake_webp).unwrap();

    let (q1_id, sale1_id) = {
        let mut c = conn1.lock().unwrap();
        let tx = c.transaction().unwrap();
        rename_current_device(&tx, &ctx1, "PC Taller").unwrap();
        update_sync_config(
            &tx,
            &ctx1,
            UpdateSyncConfigInput {
                sync_mode: "hybrid_cloud".into(),
                cloud_endpoint: Some(endpoint.clone()),
                sync_token: Some(token.into()),
                keep_existing_token: None,
                auto_sync_interval_secs: Some(30),
                ..Default::default()
            },
        )
        .unwrap();

        let contact = create_contact(
            &tx,
            &ctx1,
            ContactInput {
                contact_type: "customer".into(),
                icon: Some("🏢".into()),
                display_name: "Hotel Katuxlan".into(),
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

        let q = create_quotation(&tx, &ctx1, "production", Some(&contact.contact.id)).unwrap();
        let saved_q = save_quotation(
            &tx,
            &ctx1,
            QuotationDraft {
                id: q.id.clone(),
                quotation_type: "production".into(),
                icon: Some("🔑".into()),
                title: "Llaveros Hotel".into(),
                description: Some("Con imagen adjunta".into()),
                contact_id: Some(contact.contact.id.clone()),
                category_id: None,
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
                image_path: Some("attachments/sample_test.webp".into()),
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

        let s = create_from_quotation(&tx, &ctx1, &saved_q.id, 10_000, Some(&contact.contact.id)).unwrap();
        enqueue_full_workspace(&tx, &ctx1).unwrap();
        tx.commit().unwrap();
        (saved_q.id, s.id)
    };

    let report1 = sync_now(&http, &conn1, &ctx1_mutex, &att1).await.unwrap();
    assert!(report1.pushed >= 3, "expected pushed records from dev1");
    assert_eq!(report1.blobs_uploaded, 1);

    // --- Device 2: Laptop Oficina ---
    let (conn2, ctx2_initial) = init_db(dev2_dir.join("pingu.db")).unwrap();
    let att2 = dev2_dir.join("attachments");
    fs::create_dir_all(&att2).unwrap();
    let conn2 = Mutex::new(conn2);
    let ctx2_mutex = Mutex::new(ctx2_initial.clone());

    {
        let mut c = conn2.lock().unwrap();
        let tx = c.transaction().unwrap();
        rename_current_device(&tx, &ctx2_initial, "Laptop Oficina").unwrap();
        tx.commit().unwrap();
    }

    let join_report = join_cloud_workspace(
        &http,
        &conn2,
        &ctx2_mutex,
        &att2,
        &ctx1.workspace_id,
        &endpoint,
        Some(token),
        30,
    )
    .await
    .unwrap();
    assert!(join_report.pulled >= 3, "expected dev2 to pull workspace docs");
    assert_eq!(join_report.blobs_downloaded, 1);
    assert_eq!(fs::read(att2.join("sample_test.webp")).unwrap(), fake_webp);

    let ctx2: Ctx = ctx2_mutex.lock().unwrap().clone();
    assert_eq!(ctx2.workspace_id, ctx1.workspace_id);

    // Verify Device 2 received short_code D02, sees both named devices, and has the synced quote + sale
    {
        let c = conn2.lock().unwrap();
        let cfg2 = get_sync_config(&c, &ctx2).unwrap();
        assert_eq!(cfg2.current_device.name, "Laptop Oficina");
        assert_eq!(cfg2.current_device.short_code, "D02");
        assert_eq!(cfg2.devices.len(), 2);
        assert!(cfg2.devices.iter().any(|d| d.name == "PC Taller" && d.short_code == "D01"));

        let q_on_2 = get_quotation(&c, &ctx2, &q1_id).unwrap();
        assert_eq!(q_on_2.title, "Llaveros Hotel");
        assert_eq!(q_on_2.image_path.as_deref(), Some("attachments/sample_test.webp"));

        let s_on_2 = get_sale(&c, &ctx2, &sale1_id).unwrap();
        assert_eq!(s_on_2.image_path.as_deref(), Some("attachments/sample_test.webp"));
    }

    // Device 2 creates its own quotation (gets COT-D02-000001) & records a payment on Device 1's sale
    let q2_id = {
        let mut c = conn2.lock().unwrap();
        let tx = c.transaction().unwrap();
        let q2 = create_quotation(&tx, &ctx2, "service", None).unwrap();
        assert!(q2.folio.starts_with("COT-D02-"), "got folio {}", q2.folio);
        let q2 = save_quotation(
            &tx,
            &ctx2,
            QuotationDraft {
                id: q2.id.clone(),
                quotation_type: "service".into(),
                icon: Some("🛠️".into()),
                title: "Diseño 3D Laptop".into(),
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

        add_payment(&tx, &ctx2, &sale1_id, 500_000, "transfer", Some("SPEI-2"), None).unwrap();
        tx.commit().unwrap();
        q2.id
    };

    sync_now(&http, &conn2, &ctx2_mutex, &att2).await.unwrap();
    sync_now(&http, &conn1, &ctx1_mutex, &att1).await.unwrap();

    // Device 1 sees Device 2's quotation & payment, plus Device 2's name
    {
        let c1 = conn1.lock().unwrap();
        let q2_on_1 = get_quotation(&c1, &ctx1, &q2_id).unwrap();
        assert_eq!(q2_on_1.title, "Diseño 3D Laptop");
        assert!(q2_on_1.folio.starts_with("COT-D02-"));

        let s_on_1 = get_sale(&c1, &ctx1, &sale1_id).unwrap();
        assert_eq!(s_on_1.paid_total_scaled, 500_000);
        assert_eq!(s_on_1.payments.len(), 1);
    }

    // --- Concurrent offline edits -> Conflict detection & resolution ---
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
                title: "Llaveros (Edición PC Taller)".into(),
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
                title: "Llaveros (Edición Laptop)".into(),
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

    // PC Taller pushes first, Laptop Oficina pulls -> conflict recorded!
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
        assert_eq!(resolved_q.title, "Llaveros (Edición PC Taller)");
    }

    let _ = fs::remove_dir_all(&temp_root);
}
