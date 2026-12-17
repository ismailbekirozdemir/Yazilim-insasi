pub mod auth_routes;
pub mod musteri_routes;
pub mod oda_routes;
pub mod odeme_routes;
pub mod rapor_routes;
pub mod rezervasyon_routes;

use crate::middleware::auth::require_auth;
use crate::state::AppState;
use axum::{Router, middleware};
use tower_http::services::{ServeDir, ServeFile};

pub fn build_router(state: AppState) -> Router {
    let protected_api = Router::new()
        .merge(rapor_routes::routes())
        .merge(oda_routes::routes())
        .merge(musteri_routes::routes())
        .merge(rezervasyon_routes::routes())
        .merge(odeme_routes::routes())
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth));

    let frontend_dir = if std::path::Path::new("../frontend").exists() {
        "../frontend"
    } else {
        "frontend"
    };
    let index_file = format!("{}/index.html", frontend_dir);
    let static_service =
        ServeDir::new(frontend_dir).not_found_service(ServeFile::new(index_file));

    Router::new()
        .merge(auth_routes::public_routes())
        .merge(auth_routes::protected_routes(state.clone()))
        .merge(protected_api)
        .fallback_service(static_service)
        .with_state(state)
}
