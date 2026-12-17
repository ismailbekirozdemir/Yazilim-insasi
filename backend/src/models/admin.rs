use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct Admin {
    pub admin_id: i32,
    pub kullanici_adi: String,
    pub sifre_hash: String,
    pub ad_soyad: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub kullanici_adi: String,
    pub sifre: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdminInfo {
    pub admin_id: i32,
    pub kullanici_adi: String,
    pub ad_soyad: Option<String>,
}
