use crate::handlers::musteri_handler;
use crate::state::AppState;
use axum::{
    Router,
    routing::get,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/musteriler",
            get(musteri_handler::listele).post(musteri_handler::ekle),
        )
        .route(
            "/api/musteriler/tc/{tc}",
            get(musteri_handler::tc_ile_getir),
        )
}
