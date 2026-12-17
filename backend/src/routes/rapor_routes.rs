use crate::handlers::rapor_handler;
use crate::state::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/raporlar/ozet", get(rapor_handler::ozet))
        .route(
            "/api/raporlar/gecikmis-cikislari-kapat",
            post(rapor_handler::gecikmis_cikislari_kapat),
        )
}
