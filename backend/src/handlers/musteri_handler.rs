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
    let bugun = chrono::Local::now().date_naive();
    let musteri = req.dogrula(bugun)?;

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
