use crate::handlers::auth_handler;
use crate::middleware::auth::require_auth;
use crate::state::AppState;
use axum::{
    Router, middleware,
    routing::{get, post},
};

pub fn public_routes() -> Router<AppState> {
    Router::new()
        .route("/api/auth/login", post(auth_handler::login))
        .route("/api/auth/logout", post(auth_handler::logout))
}

pub fn protected_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/api/auth/me", get(auth_handler::me))
        .route_layer(middleware::from_fn_with_state(state, require_auth))
}
