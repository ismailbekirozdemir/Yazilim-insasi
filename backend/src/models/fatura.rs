use crate::error::AppError;
use crate::models::OdemeYontemi;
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
    #[allow(clippy::too_many_arguments)]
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
    pub fatura_basligi: Option<String>,
    pub vergi_no: Option<String>,
    pub fatura_adresi: Option<String>,
    pub toplam_tutar: Option<Decimal>,
    pub odeme_yontemi: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HazirFatura {
    pub fatura_basligi: String,
    pub vergi_no: String,
    pub fatura_adresi: String,
    pub odeme_yontemi: OdemeYontemi,
}

impl HazirFatura {
    pub fn varsayilanlarla_doldur(
        fatura_basligi: Option<&str>,
        vergi_no: Option<&str>,
        fatura_adresi: Option<&str>,
        odeme_yontemi: Option<&str>,
        musteri_ad_soyad: &str,
        musteri_tc: &str,
    ) -> Result<Self, AppError> {
        let baslik = fatura_basligi
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(musteri_ad_soyad)
            .to_string();

        let vergi = vergi_no
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(musteri_tc)
            .to_string();

        let adres = fatura_adresi
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("Belirtilmedi")
            .to_string();

        let odeme = match odeme_yontemi.map(str::trim).filter(|s| !s.is_empty()) {
            Some(yontem) => OdemeYontemi::parse(yontem)?,
            None => OdemeYontemi::Nakit,
        };

        Ok(Self {
            fatura_basligi: baslik,
            vergi_no: vergi,
            fatura_adresi: adres,
            odeme_yontemi: odeme,
        })
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bos_fatura_alanlari_varsayilanlarla_doldurulur() {
        let hazir = HazirFatura::varsayilanlarla_doldur(
            Some("   "),
            None,
            Some(""),
            None,
            "Ahmet Yılmaz",
            "12345678901",
        )
        .expect("varsayilan fatura");

        assert_eq!(hazir.fatura_basligi, "Ahmet Yılmaz");
        assert_eq!(hazir.vergi_no, "12345678901");
        assert_eq!(hazir.fatura_adresi, "Belirtilmedi");
        assert_eq!(hazir.odeme_yontemi, OdemeYontemi::Nakit);
    }

    #[test]
    fn gecersiz_odeme_yontemi_reddedilir() {
        let sonuc = HazirFatura::varsayilanlarla_doldur(
            Some("ABC Ltd."),
            Some("1111111111"),
            Some("Ankara"),
            Some("Kripto"),
            "Ahmet Yılmaz",
            "12345678901",
        );

        assert!(sonuc.is_err());
    }
}
