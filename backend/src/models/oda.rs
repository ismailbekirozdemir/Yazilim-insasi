use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Odalar {
    pub oda_kapasite: i32,
    pub oda_id: i32,
    pub oda_no: String,
    pub oda_durum: Option<String>,
}

impl Odalar {
    pub fn new(
        oda_kapasite: i32,
        oda_id: i32,
        oda_no: String,
        oda_durum: Option<String>,
    ) -> Self {
        Self {
            oda_kapasite,
            oda_id,
            oda_no,
            oda_durum,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct OdaBilgisi {
    pub oda_id: i32,
    pub oda_kapasite: i32,
    pub oda_no: String,
    pub oda_durum: String,
}

#[derive(Debug, Deserialize)]
pub struct OdaEkleRequest {
    pub oda_no: String,
    pub oda_kapasite: i32,
}

#[derive(Debug, Deserialize)]
pub struct OdaDurumRequest {
    pub oda_durum: String,
}

#[derive(Debug, Deserialize)]
pub struct OdaMusaitlikQuery {
    pub giris_tarihi: NaiveDate,
    pub cikis_tarihi: NaiveDate,
}
