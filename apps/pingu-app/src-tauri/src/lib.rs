mod commands;
mod error;
mod state;

use std::sync::Mutex;

use tauri::Manager;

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
            let (conn, ctx) = pingu_database::init_db(&db_path)?;
            app.manage(AppState {
                conn: Mutex::new(conn),
                ctx,
                db_path: db_path_str,
                attachments_dir,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::app_bootstrap,
            commands::app::quick_find,
            commands::app::list_recent_docs,
            commands::app::list_trash,
            commands::app::restore_doc,
            commands::attachments::attachment_save,
            commands::attachments::attachment_read_data_url,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::list_units,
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
            commands::sales::list_sales,
            commands::sales::get_sale,
            commands::sales::create_sale_from_quotation,
            commands::sales::add_sale_item_from_quotation,
            commands::sales::add_sale_payment,
            commands::sales::update_sale_meta,
            commands::sales::delete_sale,
            commands::sales::sales_summary,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
