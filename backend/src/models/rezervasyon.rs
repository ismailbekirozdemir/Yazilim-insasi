use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Rezervasyon {
    pub musteri_id: i32,
    pub oda_id: i32,
    pub rezervasyon_id: i32,
    pub giris_tarihi: NaiveDate,
    pub cikis_tarihi: NaiveDate,
    pub toplam_ucret: Option<Decimal>,
    pub odendi_mi: Option<bool>,
    pub durum: Option<String>,
}

impl Rezervasyon {
    pub fn new(
        musteri_id: i32,
        oda_id: i32,
        rezervasyon_id: i32,
        giris_tarihi: NaiveDate,
        cikis_tarihi: NaiveDate,
        toplam_ucret: Option<Decimal>,
        odendi_mi: Option<bool>,
        durum: Option<String>,
    ) -> Self {
        Self {
            musteri_id,
            oda_id,
            rezervasyon_id,
            giris_tarihi,
            cikis_tarihi,
            toplam_ucret,
            odendi_mi,
            durum,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct BorcBilgisi {
    pub rezervasyon_id: i32,
    pub ad: String,
    pub soyad: String,
    pub toplam_ucret: Decimal,
}

#[derive(Debug, Serialize, FromRow)]
pub struct RezervasyonDetay {
    pub rezervasyon_id: i32,
    pub musteri_id: i32,
    pub musteri_ad_soyad: String,
    pub musteri_telefon: String,
    pub oda_id: i32,
    pub oda_no: String,
    pub giris_tarihi: NaiveDate,
    pub cikis_tarihi: NaiveDate,
    pub toplam_ucret: Option<Decimal>,
    pub odendi_mi: Option<bool>,
    pub durum: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RezervasyonEkleRequest {
    pub musteri_id: i32,
    pub oda_id: i32,
    pub giris_tarihi: NaiveDate,
    pub cikis_tarihi: NaiveDate,
    pub toplam_ucret: Option<Decimal>,
    pub odendi_mi: Option<bool>,
    pub ek_misafir_idler: Option<Vec<i32>>,
}

#[derive(Debug, Deserialize)]
pub struct MisafirEkleRequest {
    pub musteri_id: i32,
}
