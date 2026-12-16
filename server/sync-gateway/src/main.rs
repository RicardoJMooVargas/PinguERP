use std::sync::Arc;

use pingu_sync_gateway::{build_router, storage::GatewayState};

#[tokio::main]
async fn main() {
    let addr = std::env::var("PINGU_SYNC_ADDR").unwrap_or_else(|_| "0.0.0.0:8787".to_string());
    let data_dir =
        std::env::var("PINGU_SYNC_DATA_DIR").unwrap_or_else(|_| "./sync-data".to_string());
    let token = std::env::var("PINGU_SYNC_TOKEN").ok();

    if token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .is_none()
    {
        eprintln!(
            "[pingu-sync-gateway] ADVERTENCIA: PINGU_SYNC_TOKEN no está definido; aceptando clientes sin autenticación Bearer."
        );
    }

    let state = Arc::new(
        GatewayState::open(&data_dir, token).expect("No se pudo abrir la base de datos del gateway"),
    );
    let app = build_router(state);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("No se pudo enlazar el puerto TCP");
    println!("[pingu-sync-gateway] Escuchando en http://{addr} (datos en {data_dir})");

    axum::serve(listener, app)
        .await
        .expect("Error ejecutando servidor HTTP");
}
