use crate::db::Db;
use crate::error::AppError;
use crate::models::RezervasyonDetay;
use crate::state::AppState;
use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Debug, Deserialize)]
pub struct OdemeQuery {
    pub telefon: Option<String>,
}

pub async fn odeme_listele(
    State(state): State<AppState>,
    Query(query): Query<OdemeQuery>,
) -> Result<Json<Vec<RezervasyonDetay>>, AppError> {
    let liste = Db::tum_odemeleri_getir(&state.pool, query.telefon.as_deref()).await?;
    Ok(Json(liste))
}

pub async fn odeme_al(
    State(state): State<AppState>,
    Path(rez_id): Path<i32>,
) -> Result<Json<Value>, AppError> {
    let odendi = Db::borc_ode_id_ile(&state.pool, rez_id).await?;
    if !odendi {
        return Err(AppError::BadRequest(
            "Ödeme işlenemedi (rezervasyon zaten ödenmiş veya iptal edilmiş olabilir).".to_string(),
        ));
    }

    Ok(Json(json!({ "mesaj": "Ödeme alındı." })))
}
