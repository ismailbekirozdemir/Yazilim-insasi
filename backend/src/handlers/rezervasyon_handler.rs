use crate::db::Db;
use crate::error::AppError;
use crate::models::{MisafirEkleRequest, RezervasyonDetay, RezervasyonEkleRequest};
use crate::state::AppState;
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Debug, Deserialize)]
pub struct RezervasyonFiltreQuery {
    pub durum: Option<String>,
}

pub async fn listele(
    State(state): State<AppState>,
    Query(query): Query<RezervasyonFiltreQuery>,
) -> Result<Json<Vec<RezervasyonDetay>>, AppError> {
    let liste = Db::tum_rezervasyonlari_getir(&state.pool, query.durum.as_deref()).await?;
    Ok(Json(liste))
}

pub async fn ekle(
    State(state): State<AppState>,
    Json(req): Json<RezervasyonEkleRequest>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    if req.cikis_tarihi <= req.giris_tarihi {
        return Err(AppError::BadRequest(
            "Çıkış tarihi giriş tarihinden sonra olmalıdır.".to_string(),
        ));
    }

    let musait = Db::oda_musait_mi(
        &state.pool,
        &req.oda_id,
        &req.giris_tarihi,
        &req.cikis_tarihi,
        &None,
    )
    .await?;

    if !musait {
        return Err(AppError::Conflict(
            "Seçilen oda belirtilen tarih aralığında müsait değil.".to_string(),
        ));
    }

    let rez_id = Db::rezervasyon_olustur_tam(&state.pool, &req).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "mesaj": "Rezervasyon oluşturuldu.", "rezervasyon_id": rez_id })),
    ))
}

pub async fn giris_yap(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<Value>, AppError> {
    let ok = Db::rezervasyon_giris_yapti_id_ile(&state.pool, id).await?;
    if !ok {
        return Err(AppError::BadRequest(
            "Giriş işlemi yapılamadı (rezervasyon 'Onaylandi' durumda olmalı).".to_string(),
        ));
    }

    Ok(Json(json!({ "mesaj": "Müşteri girişi (check-in) yapıldı." })))
}

pub async fn cikis_yap(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<Value>, AppError> {
    let ok = Db::rezervasyon_cikis_yapti_id_ile(&state.pool, id).await?;
    if !ok {
        return Err(AppError::BadRequest(
            "Çıkış işlemi yapılamadı (rezervasyon 'Aktif' durumda olmalı).".to_string(),
        ));
    }

    Ok(Json(json!({ "mesaj": "Müşteri çıkışı (check-out) yapıldı." })))
}

pub async fn iptal_et(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<Value>, AppError> {
    let ok = Db::rezervasyon_iptal_id_ile(&state.pool, id).await?;
    if !ok {
        return Err(AppError::BadRequest(
            "İptal işlemi yapılamadı (rezervasyon bulunamadı veya zaten tamamlandı/iptal edildi)."
                .to_string(),
        ));
    }

    Ok(Json(json!({ "mesaj": "Rezervasyon iptal edildi." })))
}

pub async fn misafir_ekle(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(req): Json<MisafirEkleRequest>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    Db::musteri_misafir_ekle(&state.pool, &req.musteri_id, &id).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "mesaj": "Ek misafir rezervasyona eklendi." })),
    ))
}
