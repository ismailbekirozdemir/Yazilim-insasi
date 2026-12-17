use crate::db::Db;
use crate::error::AppError;
use crate::models::{OdaBilgisi, OdaDurumRequest, OdaEkleRequest, OdaMusaitlikQuery, Odalar};
use crate::state::AppState;
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde_json::{Value, json};

pub async fn listele(State(state): State<AppState>) -> Result<Json<Vec<OdaBilgisi>>, AppError> {
    let odalar = Db::tum_odalari_getir(&state.pool).await?;
    Ok(Json(odalar))
}

pub async fn ekle(
    State(state): State<AppState>,
    Json(req): Json<OdaEkleRequest>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let oda_no = req.oda_no.trim();
    if oda_no.is_empty() {
        return Err(AppError::BadRequest("Oda numarası boş olamaz.".to_string()));
    }
    if req.oda_kapasite <= 0 {
        return Err(AppError::BadRequest(
            "Oda kapasitesi 0'dan büyük olmalıdır.".to_string(),
        ));
    }

    let yeni_oda = Odalar::new(req.oda_kapasite, 0, oda_no.to_string(), None);
    Db::oda_ekle(&state.pool, &yeni_oda).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "mesaj": "Oda eklendi.", "oda_no": oda_no })),
    ))
}

pub async fn durum_guncelle(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(req): Json<OdaDurumRequest>,
) -> Result<Json<Value>, AppError> {
    let durum = req.oda_durum.trim();
    if !matches!(durum, "Müsait" | "Dolu" | "Temizlenecek" | "Bakımda") {
        return Err(AppError::BadRequest(
            "Geçersiz oda durumu. Geçerli değerler: Müsait, Dolu, Temizlenecek, Bakımda"
                .to_string(),
        ));
    }

    let guncellendi = Db::oda_durum_duzenle_id_ile(&state.pool, id, durum).await?;
    if !guncellendi {
        return Err(AppError::NotFound("Oda bulunamadı.".to_string()));
    }

    Ok(Json(json!({ "mesaj": "Oda durumu güncellendi." })))
}

pub async fn temizlik_tamamla(
    State(state): State<AppState>,
    Path(oda_no): Path<String>,
) -> Result<Json<Value>, AppError> {
    let tamam = Db::temizlik_tamamlandi(&state.pool, &oda_no).await?;
    if !tamam {
        return Err(AppError::NotFound("Oda bulunamadı.".to_string()));
    }

    Ok(Json(json!({ "mesaj": "Oda temizliği tamamlandı, müsait duruma alındı." })))
}

pub async fn musaitlik_kontrol(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Query(query): Query<OdaMusaitlikQuery>,
) -> Result<Json<Value>, AppError> {
    if query.cikis_tarihi <= query.giris_tarihi {
        return Err(AppError::BadRequest(
            "Çıkış tarihi giriş tarihinden sonra olmalıdır.".to_string(),
        ));
    }

    let musait = Db::oda_musait_mi(
        &state.pool,
        &id,
        &query.giris_tarihi,
        &query.cikis_tarihi,
        &None,
    )
    .await?;

    Ok(Json(json!({ "oda_id": id, "musait": musait })))
}

pub async fn musait_odalari_listele(
    State(state): State<AppState>,
    Query(query): Query<OdaMusaitlikQuery>,
) -> Result<Json<Vec<OdaBilgisi>>, AppError> {
    if query.cikis_tarihi <= query.giris_tarihi {
        return Err(AppError::BadRequest(
            "Çıkış tarihi giriş tarihinden sonra olmalıdır.".to_string(),
        ));
    }

    let odalar =
        Db::musait_odalari_getir(&state.pool, &query.giris_tarihi, &query.cikis_tarihi).await?;
    Ok(Json(odalar))
}
