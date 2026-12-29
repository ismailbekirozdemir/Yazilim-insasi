use crate::handlers::rezervasyon_handler;
use crate::state::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/rezervasyonlar",
            get(rezervasyon_handler::listele).post(rezervasyon_handler::ekle),
        )
        .route(
            "/api/rezervasyonlar/{id}/giris",
            post(rezervasyon_handler::giris_yap),
        )
        .route(
            "/api/rezervasyonlar/{id}/cikis",
            post(rezervasyon_handler::cikis_yap),
        )
        .route(
            "/api/rezervasyonlar/{id}/iptal",
            post(rezervasyon_handler::iptal_et),
        )
        .route(
            "/api/rezervasyonlar/{id}/misafir",
            get(rezervasyon_handler::misafirleri_listele)
                .post(rezervasyon_handler::misafir_ekle),
        )
}
