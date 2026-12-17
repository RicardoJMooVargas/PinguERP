mod commands;
mod error;
mod state;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tauri::{Emitter, Manager};

use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db_path = dir.join("pingu.db");
            let db_path_str = db_path.to_string_lossy().to_string();
            let attachments_dir = dir.join("attachments");
            std::fs::create_dir_all(&attachments_dir)?;
            let files_dir = dir.join("project_files");
            std::fs::create_dir_all(&files_dir)?;
            let (conn, ctx) = pingu_database::init_db(&db_path)?;

            let conn_arc = Arc::new(Mutex::new(conn));
            let ctx_arc = Arc::new(Mutex::new(ctx));
            let http = reqwest::Client::builder()
                .timeout(Duration::from_secs(20))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new());

            // Background Cloud Sync Worker (only syncs when sync_mode == 'hybrid_cloud')
            let bg_conn = Arc::clone(&conn_arc);
            let bg_ctx = Arc::clone(&ctx_arc);
            let bg_att = attachments_dir.clone();
            let bg_http = http.clone();
            let bg_app = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_secs(4)).await;
                loop {
                    let (mode, interval_secs) = {
                        let c = bg_conn.lock().unwrap_or_else(|e| e.into_inner());
                        let cur_ctx = bg_ctx.lock().unwrap_or_else(|e| e.into_inner()).clone();
                        match pingu_sync::devices::read_raw_sync_credentials(&c, &cur_ctx.workspace_id) {
                            Ok(creds) => (
                                creds.sync_mode,
                                creds.auto_sync_interval_secs.clamp(10, 3600) as u64,
                            ),
                            Err(_) => ("local_only".to_string(), 30),
                        }
                    };

                    if mode == "hybrid_cloud" {
                        match pingu_sync::sync_now(&bg_http, &bg_conn, &bg_ctx, &bg_att).await {
                            Ok(report) => {
                                if report.pulled > 0 || report.pushed > 0 || report.conflicts > 0 {
                                    let _ = bg_app.emit("pingu:sync-updated", ());
                                }
                            }
                            Err(_) => {
                                let _ = bg_app.emit("pingu:sync-updated", ());
                            }
                        }
                    }

                    tokio::time::sleep(Duration::from_secs(interval_secs)).await;
                }
            });

            app.manage(AppState {
                conn: conn_arc,
                ctx: ctx_arc,
                db_path: db_path_str,
                attachments_dir,
                files_dir,
                http,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::app_bootstrap,
            commands::app::complete_onboarding,
            commands::app::reset_local_database,
            commands::app::quick_find,
            commands::app::list_recent_docs,
            commands::app::list_trash,
            commands::app::restore_doc,
            commands::attachments::attachment_save,
            commands::attachments::attachment_read_data_url,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::list_units,
            commands::sync::get_sync_config,
            commands::sync::update_sync_config,
            commands::sync::rename_current_device,
            commands::sync::get_sync_status,
            commands::sync::sync_test_connection,
            commands::sync::sync_list_s3_workspaces,
            commands::sync::sync_now,
            commands::sync::sync_enqueue_full_workspace,
            commands::sync::sync_join_workspace,
            commands::sync::list_sync_conflicts,
            commands::sync::resolve_sync_conflict,
            commands::contacts::list_contacts,
            commands::contacts::get_contact,
            commands::contacts::create_contact,
            commands::contacts::update_contact,
            commands::contacts::delete_contact,
            commands::catalog::list_catalog_items,
            commands::catalog::get_catalog_item,
            commands::catalog::create_catalog_item,
            commands::catalog::update_catalog_item,
            commands::catalog::delete_catalog_item,
            commands::catalog::catalog_unit_cost,
            commands::catalog::list_machines,
            commands::catalog::get_machine,
            commands::catalog::create_machine,
            commands::catalog::update_machine,
            commands::catalog::delete_machine,
            commands::catalog::list_rates,
            commands::catalog::get_rate,
            commands::catalog::create_rate,
            commands::catalog::update_rate,
            commands::catalog::delete_rate,
            commands::quotations::list_quotations,
            commands::quotations::get_quotation,
            commands::quotations::create_quotation,
            commands::quotations::save_quotation,
            commands::quotations::calc_quotation,
            commands::quotations::duplicate_quotation,
            commands::quotations::delete_quotation,
            commands::quotations::publish_quotation_as_product,
            commands::quotations::list_quotation_categories,
            commands::quotations::create_quotation_category,
            commands::quotations::delete_quotation_category,
            commands::files::list_document_files,
            commands::files::files_summary,
            commands::files::save_document_file,
            commands::files::delete_document_file,
            commands::files::upload_document_file,
            commands::files::download_document_file,
            commands::files::open_document_file,
            commands::files::open_document_folder,
            commands::files::read_document_file_data_url,
            commands::sales::list_sales,
            commands::sales::get_sale,
            commands::sales::create_sale_from_quotation,
            commands::sales::add_sale_item_from_quotation,
            commands::sales::add_sale_payment,
            commands::sales::update_sale_meta,
            commands::sales::delete_sale,
            commands::sales::sales_summary,
            commands::tasks::list_tasks,
            commands::tasks::get_task,
            commands::tasks::create_task,
            commands::tasks::update_task,
            commands::tasks::delete_task,
            commands::tasks::tasks_summary,
            commands::tasks::convert_task_to_sale,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
