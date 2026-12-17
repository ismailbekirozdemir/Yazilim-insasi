use crate::handlers::oda_handler;
use crate::state::AppState;
use axum::{
    Router,
    routing::{get, patch, post},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/odalar",
            get(oda_handler::listele).post(oda_handler::ekle),
        )
        .route("/api/odalar/musait", get(oda_handler::musait_odalari_listele))
        .route("/api/odalar/{id}/durum", patch(oda_handler::durum_guncelle))
        .route(
            "/api/odalar/{oda_no}/temizlik-tamamla",
            post(oda_handler::temizlik_tamamla),
        )
        .route(
            "/api/odalar/{id}/musaitlik",
            get(oda_handler::musaitlik_kontrol),
        )
}
