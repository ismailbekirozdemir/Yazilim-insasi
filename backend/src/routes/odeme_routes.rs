use crate::handlers::odeme_handler;
use crate::state::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/odemeler", get(odeme_handler::odeme_listele))
        .route("/api/odemeler/{rez_id}/ode", post(odeme_handler::odeme_al))
}
