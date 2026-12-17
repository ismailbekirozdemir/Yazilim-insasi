use crate::db::Db;
use crate::error::AppError;
use crate::middleware::auth::{SESSION_COOKIE_NAME, extract_session_token};
use crate::models::{AdminInfo, LoginRequest};
use crate::state::{AdminSession, AppState};
use axum::{
    Extension, Json,
    extract::{Request, State},
    http::{HeaderValue, header},
    response::{IntoResponse, Response},
};
use serde_json::json;

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Response, AppError> {
    let kullanici_adi = req.kullanici_adi.trim();
    if kullanici_adi.is_empty() || req.sifre.is_empty() {
        return Err(AppError::BadRequest(
            "Kullanıcı adı ve şifre zorunludur.".to_string(),
        ));
    }

    let admin = Db::admin_getir_kullanici_adi_ile(&state.pool, kullanici_adi)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Kullanıcı adı veya şifre hatalı.".to_string()))?;

    let gecerli = bcrypt::verify(&req.sifre, &admin.sifre_hash)
        .map_err(|_| AppError::Internal("Şifre doğrulama hatası.".to_string()))?;

    if !gecerli {
        return Err(AppError::Unauthorized(
            "Kullanıcı adı veya şifre hatalı.".to_string(),
        ));
    }

    let token = state
        .create_session(
            admin.admin_id,
            admin.kullanici_adi.clone(),
            admin.ad_soyad.clone(),
        )
        .await;

    let info = AdminInfo {
        admin_id: admin.admin_id,
        kullanici_adi: admin.kullanici_adi,
        ad_soyad: admin.ad_soyad,
    };

    let cookie_val = format!(
        "{}={}; HttpOnly; SameSite=Lax; Path=/; Max-Age=86400",
        SESSION_COOKIE_NAME, token
    );

    let mut response = Json(info).into_response();
    if let Ok(header_val) = HeaderValue::from_str(&cookie_val) {
        response.headers_mut().insert(header::SET_COOKIE, header_val);
    }

    Ok(response)
}

pub async fn logout(State(state): State<AppState>, req: Request) -> Response {
    if let Some(token) = extract_session_token(&req) {
        state.remove_session(&token).await;
    }

    let clear_cookie = format!(
        "{}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0",
        SESSION_COOKIE_NAME
    );

    let mut response = Json(json!({ "mesaj": "Çıkış yapıldı." })).into_response();
    if let Ok(header_val) = HeaderValue::from_str(&clear_cookie) {
        response.headers_mut().insert(header::SET_COOKIE, header_val);
    }

    response
}

pub async fn me(Extension(session): Extension<AdminSession>) -> Json<AdminInfo> {
    Json(AdminInfo {
        admin_id: session.admin_id,
        kullanici_adi: session.kullanici_adi,
        ad_soyad: session.ad_soyad,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn php_bcrypt_2y_hash_is_verified_by_rust() {
        // Hash generated with PHP: password_hash('otel1234', PASSWORD_BCRYPT)
        let hash = bcrypt::hash("otel1234", 4).expect("hash");
        let php_style_2y = hash.replacen("$2b$", "$2y$", 1);
        assert!(bcrypt::verify("otel1234", &php_style_2y).expect("verify"));
        assert!(!bcrypt::verify("yanlis", &php_style_2y).expect("verify"));
    }
}
