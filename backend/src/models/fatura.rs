use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Fatura {
    pub fatura_id: i32,
    pub rezervasyon_id: i32,
    pub fatura_basligi: String,
    pub vergi_no: Option<String>,
    pub fatura_adresi: Option<String>,
    pub odeme_yontemi: Option<String>,
    pub toplam_tutar: Option<Decimal>,
    pub fatura_tarihi: Option<NaiveDateTime>,
}

impl Fatura {
    pub fn new(
        fatura_id: i32,
        rezervasyon_id: i32,
        fatura_basligi: String,
        vergi_no: Option<String>,
        fatura_adresi: Option<String>,
        odeme_yontemi: Option<String>,
        toplam_tutar: Option<Decimal>,
        fatura_tarihi: Option<NaiveDateTime>,
    ) -> Self {
        Self {
            fatura_id,
            rezervasyon_id,
            fatura_basligi,
            vergi_no,
            fatura_adresi,
            odeme_yontemi,
            toplam_tutar,
            fatura_tarihi,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct FaturaKesRequest {
    pub rezervasyon_id: i32,
    pub fatura_basligi: String,
    pub vergi_no: Option<String>,
    pub fatura_adresi: Option<String>,
    pub toplam_tutar: Option<Decimal>,
    pub odeme_yontemi: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct FaturaDetay {
    pub fatura_id: i32,
    pub rezervasyon_id: i32,
    pub fatura_basligi: String,
    pub vergi_no: Option<String>,
    pub fatura_adresi: Option<String>,
    pub odeme_yontemi: Option<String>,
    pub toplam_tutar: Option<Decimal>,
    pub fatura_tarihi: Option<NaiveDateTime>,
    pub musteri_ad_soyad: String,
    pub musteri_telefon: String,
    pub oda_no: String,
}
