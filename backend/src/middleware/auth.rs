use crate::error::AppError;
use crate::state::AppState;
use axum::{
    extract::{Request, State},
    http::header,
    middleware::Next,
    response::Response,
};

pub const SESSION_COOKIE_NAME: &str = "admin_session";

pub fn extract_session_token(req: &Request) -> Option<String> {
    if let Some(auth_header) = req.headers().get(header::AUTHORIZATION) {
        if let Ok(auth_str) = auth_header.to_str() {
            if let Some(token) = auth_str.strip_prefix("Bearer ") {
                let trimmed = token.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }

    if let Some(cookie_header) = req.headers().get(header::COOKIE) {
        if let Ok(cookie_str) = cookie_header.to_str() {
            for part in cookie_str.split(';') {
                let part = part.trim();
                if let Some((name, value)) = part.split_once('=') {
                    if name.trim() == SESSION_COOKIE_NAME {
                        let val = value.trim();
                        if !val.is_empty() {
                            return Some(val.to_string());
                        }
                    }
                }
            }
        }
    }

    None
}

pub async fn require_auth(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = extract_session_token(&req)
        .ok_or_else(|| AppError::Unauthorized("Oturum bulunamadı. Lütfen giriş yapın.".to_string()))?;

    let session = state
        .get_session(&token)
        .await
        .ok_or_else(|| AppError::Unauthorized("Oturum süresi dolmuş veya geçersiz.".to_string()))?;

    req.extensions_mut().insert(session);
    Ok(next.run(req).await)
}
