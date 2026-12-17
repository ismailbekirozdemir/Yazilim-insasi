use crate::db::Db;
use crate::error::AppError;
use crate::models::{Musteri, MusteriEkleRequest};
use crate::state::AppState;
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Debug, Deserialize)]
pub struct AramaQuery {
    pub q: Option<String>,
}

pub async fn listele(
    State(state): State<AppState>,
    Query(query): Query<AramaQuery>,
) -> Result<Json<Vec<Musteri>>, AppError> {
    let musteriler = Db::tum_musterileri_getir(&state.pool, query.q.as_deref()).await?;
    Ok(Json(musteriler))
}

pub async fn ekle(
    State(state): State<AppState>,
    Json(req): Json<MusteriEkleRequest>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let ad = req.ad.trim();
    let soyad = req.soyad.trim();
    let tc = req.tc_kimlik.trim();
    let telefon = req.telefon.trim();

    if ad.is_empty() || soyad.is_empty() || telefon.is_empty() {
        return Err(AppError::BadRequest(
            "Ad, soyad ve telefon alanları zorunludur.".to_string(),
        ));
    }

    if tc.len() != 11 || !tc.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::BadRequest(
            "TC Kimlik numarası 11 haneli rakamlardan oluşmalıdır.".to_string(),
        ));
    }

    let email = req
        .e_mail
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let musteri = Musteri::new(
        0,
        ad.to_string(),
        soyad.to_string(),
        tc.to_string(),
        telefon.to_string(),
        req.dogum_tarihi,
        email,
    );

    let id = Db::musteri_ekle_ve_id_getir(&state.pool, &musteri).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "mesaj": "Müşteri kaydedildi.", "musteri_id": id })),
    ))
}

pub async fn tc_ile_getir(
    State(state): State<AppState>,
    Path(tc): Path<String>,
) -> Result<Json<Value>, AppError> {
    let id = Db::musteri_id_getir_tc_ile(&state.pool, &tc).await?;
    match id {
        Some(musteri_id) => Ok(Json(json!({ "musteri_id": musteri_id }))),
        None => Err(AppError::NotFound("Bu TC ile müşteri bulunamadı.".to_string())),
    }
}
