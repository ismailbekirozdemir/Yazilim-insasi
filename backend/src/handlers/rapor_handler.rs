use crate::db::Db;
use crate::error::AppError;
use crate::models::DashboardRapor;
use crate::state::AppState;
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub async fn ozet(State(state): State<AppState>) -> Result<Json<DashboardRapor>, AppError> {
    let bugun_giris_rez = Db::bugun_giris_yapacak_rez_sayisi(&state.pool).await?;
    let bugun_giris_misafir = Db::bugun_giris_yapacak_insan_sayisi(&state.pool).await?;
    let bugun_cikis_oda = Db::bugun_cikis_yapacak_oda_sayisi(&state.pool).await?;
    let bugun_cikis_misafir = Db::bugun_cikis_yapacak_insan_sayisi(&state.pool).await?;
    let toplam_ciro = Db::toplam_odenen_ciro_getir(&state.pool).await?;
    let oda_ozeti = Db::oda_durum_ozeti(&state.pool).await?;

    Ok(Json(DashboardRapor {
        bugun_giris_rez,
        bugun_giris_misafir,
        bugun_cikis_oda,
        bugun_cikis_misafir,
        toplam_ciro,
        oda_ozeti,
    }))
}

pub async fn gecikmis_cikislari_kapat(
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let kapatilan_sayisi = Db::gecikmis_cikislari_kapat(&state.pool).await?;
    Ok(Json(json!({ "kapatilan_sayisi": kapatilan_sayisi })))
}
