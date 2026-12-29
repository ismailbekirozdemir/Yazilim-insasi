use crate::error::AppError;
use crate::models::Musteri;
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
    #[allow(clippy::too_many_arguments)]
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
    pub gecelik_ucret: Option<Decimal>,
    pub toplam_ucret: Option<Decimal>,
    pub odendi_mi: Option<bool>,
    pub ek_misafir_idler: Option<Vec<i32>>,
    pub fatura_kes: Option<bool>,
    pub fatura_basligi: Option<String>,
    pub vergi_no: Option<String>,
    pub fatura_adresi: Option<String>,
    pub odeme_yontemi: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MisafirEkleRequest {
    pub musteri_id: i32,
}

#[derive(Debug, Default, Deserialize)]
pub struct CikisFaturaRequest {
    pub fatura_basligi: Option<String>,
    pub vergi_no: Option<String>,
    pub fatura_adresi: Option<String>,
    pub odeme_yontemi: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RezervasyonMisafirOzeti {
    pub rezervasyon_id: i32,
    pub oda_no: String,
    pub oda_kapasite: i32,
    pub mevcut_kisi_sayisi: usize,
    pub misafirler: Vec<Musteri>,
}

pub fn dogrula_tarih_araligi(
    giris: NaiveDate,
    cikis: NaiveDate,
    bugun: NaiveDate,
    gecmis_izni: bool,
) -> Result<i64, AppError> {
    if !gecmis_izni && giris < bugun {
        return Err(AppError::BadRequest(
            "Giriş tarihi bugünden önce olamaz.".to_string(),
        ));
    }
    let gece = (cikis - giris).num_days();
    if gece <= 0 {
        return Err(AppError::BadRequest(
            "Çıkış tarihi giriş tarihinden en az 1 gün sonra olmalıdır.".to_string(),
        ));
    }
    Ok(gece)
}

pub fn toplam_ucret_hesapla(
    gecelik_ucret: Decimal,
    giris: NaiveDate,
    cikis: NaiveDate,
) -> Result<Decimal, AppError> {
    if gecelik_ucret <= Decimal::ZERO {
        return Err(AppError::BadRequest(
            "Gecelik ücret 0'dan büyük olmalıdır.".to_string(),
        ));
    }
    let gece = (cikis - giris).num_days();
    if gece <= 0 {
        return Err(AppError::BadRequest(
            "Çıkış tarihi giriş tarihinden en az 1 gün sonra olmalıdır.".to_string(),
        ));
    }
    Ok(gecelik_ucret * Decimal::from(gece))
}

pub fn araliklar_cakisi_mi(
    mevcut_giris: NaiveDate,
    mevcut_cikis: NaiveDate,
    yeni_giris: NaiveDate,
    yeni_cikis: NaiveDate,
) -> bool {
    mevcut_giris < yeni_cikis && mevcut_cikis > yeni_giris
}

pub fn kapasite_yeterli_mi(
    oda_kapasite: i32,
    mevcut_misafir_sayisi: usize,
    eklenecek_misafir: usize,
) -> bool {
    if oda_kapasite <= 0 {
        return false;
    }
    1usize
        .saturating_add(mevcut_misafir_sayisi)
        .saturating_add(eklenecek_misafir)
        <= oda_kapasite as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tarih(yil: i32, ay: u32, gun: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(yil, ay, gun).expect("gecerli tarih")
    }

    #[test]
    fn tarih_araligi_dogrulamasi() {
        let bugun = tarih(2026, 12, 29);
        assert_eq!(
            dogrula_tarih_araligi(bugun, tarih(2027, 1, 1), bugun, false).unwrap(),
            3
        );
        assert!(dogrula_tarih_araligi(tarih(2026, 12, 28), bugun, bugun, false).is_err());
        assert!(dogrula_tarih_araligi(tarih(2026, 12, 28), bugun, bugun, true).is_ok());
        assert!(dogrula_tarih_araligi(bugun, bugun, bugun, false).is_err());
    }

    #[test]
    fn toplam_ucret_gece_sayisiyla_hesaplanir() {
        let toplam = toplam_ucret_hesapla(
            Decimal::from(1500),
            tarih(2026, 12, 1),
            tarih(2026, 12, 4),
        )
        .unwrap();
        assert_eq!(toplam, Decimal::from(4500));
        assert!(
            toplam_ucret_hesapla(Decimal::ZERO, tarih(2026, 12, 1), tarih(2026, 12, 2)).is_err()
        );
    }

    #[test]
    fn tarih_araligi_cakisma_mantigi() {
        let g1 = tarih(2026, 12, 10);
        let c1 = tarih(2026, 12, 13);
        assert!(araliklar_cakisi_mi(g1, c1, tarih(2026, 12, 12), tarih(2026, 12, 15)));
        assert!(!araliklar_cakisi_mi(g1, c1, tarih(2026, 12, 13), tarih(2026, 12, 15)));
        assert!(!araliklar_cakisi_mi(g1, c1, tarih(2026, 12, 8), tarih(2026, 12, 10)));
    }

    #[test]
    fn oda_kapasitesi_kontrol_edilir() {
        assert!(kapasite_yeterli_mi(3, 1, 1));
        assert!(!kapasite_yeterli_mi(3, 2, 1));
        assert!(!kapasite_yeterli_mi(0, 0, 0));
    }
}
