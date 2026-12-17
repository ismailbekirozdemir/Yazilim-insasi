use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Musteri {
    pub musteri_id: i32,
    pub ad: String,
    pub soyad: String,
    pub tc_kimlik: String,
    pub telefon: String,
    pub dogum_tarihi: NaiveDate,
    pub e_mail: Option<String>,
}

impl Musteri {
    pub fn new(
        musteri_id: i32,
        ad: String,
        soyad: String,
        tc_kimlik: String,
        telefon: String,
        dogum_tarihi: NaiveDate,
        e_mail: Option<String>,
    ) -> Self {
        Self {
            musteri_id,
            ad,
            soyad,
            tc_kimlik,
            telefon,
            dogum_tarihi,
            e_mail,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct MusteriEkleRequest {
    pub ad: String,
    pub soyad: String,
    pub tc_kimlik: String,
    pub telefon: String,
    pub dogum_tarihi: NaiveDate,
    pub e_mail: Option<String>,
}
