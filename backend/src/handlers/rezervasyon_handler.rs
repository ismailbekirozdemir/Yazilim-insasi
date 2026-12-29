use crate::db::Db;
use crate::error::AppError;
use crate::models::{
    CikisFaturaRequest, MisafirEkleRequest, RezervasyonDetay, RezervasyonEkleRequest,
    RezervasyonMisafirOzeti,
};
use crate::state::AppState;
use axum::{
    Json,
    body::Bytes,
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
    Db::rezervasyon_giris_yapti_id_ile(&state.pool, id).await?;

    Ok(Json(json!({ "mesaj": "Müşteri girişi (check-in) yapıldı." })))
}

pub async fn cikis_yap(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    body: Bytes,
) -> Result<Json<Value>, AppError> {
    let fatura_req = if body.iter().all(|b| b.is_ascii_whitespace()) {
        CikisFaturaRequest::default()
    } else {
        serde_json::from_slice::<CikisFaturaRequest>(&body)
            .map_err(|_| AppError::BadRequest("Geçersiz çıkış fatura verisi.".to_string()))?
    };

    Db::rezervasyon_cikis_yapti_id_ile(&state.pool, id, &fatura_req).await?;

    Ok(Json(json!({
        "mesaj": "Müşteri çıkışı (check-out) yapıldı, fatura ve tahsilat kapatıldı."
    })))
}

pub async fn iptal_et(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<Value>, AppError> {
    Db::rezervasyon_iptal_id_ile(&state.pool, id).await?;

    Ok(Json(json!({ "mesaj": "Rezervasyon iptal edildi." })))
}

pub async fn misafirleri_listele(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<RezervasyonMisafirOzeti>, AppError> {
    let ozet = Db::rezervasyon_misafirlerini_getir(&state.pool, id).await?;
    Ok(Json(ozet))
}

pub async fn misafir_ekle(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(req): Json<MisafirEkleRequest>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    Db::rezervasyon_misafir_ekle_guvenli(&state.pool, id, req.musteri_id).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "mesaj": "Ek misafir rezervasyona eklendi." })),
    ))
}
