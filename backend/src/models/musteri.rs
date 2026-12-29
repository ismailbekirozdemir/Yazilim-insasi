use crate::error::AppError;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

pub fn maskele_tc(tc: &str) -> String {
    let temiz = tc.trim();
    let karakterler: Vec<char> = temiz.chars().collect();
    if karakterler.len() <= 3 {
        return temiz.to_string();
    }
    let ilk_uc: String = karakterler[..3].iter().collect();
    format!("{}{}", ilk_uc, "*".repeat(karakterler.len() - 3))
}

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

    pub fn maskeli_tc(&self) -> String {
        maskele_tc(&self.tc_kimlik)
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

impl MusteriEkleRequest {
    pub fn dogrula(&self, bugun: NaiveDate) -> Result<Musteri, AppError> {
        let ad = self.ad.trim();
        let soyad = self.soyad.trim();
        let tc = self.tc_kimlik.trim();
        let telefon = self.telefon.trim();

        if ad.is_empty() || soyad.is_empty() || telefon.is_empty() {
            return Err(AppError::BadRequest(
                "Ad, soyad ve telefon alanları zorunludur.".to_string(),
            ));
        }

        if tc.len() != 11 || !tc.chars().all(|c| c.is_ascii_digit()) {
            return Err(AppError::BadRequest(
                "TC Kimlik numarası 11 haneli rakamlardan oluşmalıdır.".to_string(),
            ));
        }

        if self.dogum_tarihi >= bugun {
            return Err(AppError::BadRequest(
                "Doğum tarihi bugünden önceki bir tarih olmalıdır.".to_string(),
            ));
        }

        let email = self
            .e_mail
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);

        Ok(Musteri::new(
            0,
            ad.to_string(),
            soyad.to_string(),
            tc.to_string(),
            telefon.to_string(),
            self.dogum_tarihi,
            email,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tarih(yil: i32, ay: u32, gun: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(yil, ay, gun).expect("gecerli tarih")
    }

    #[test]
    fn gecerli_musteri_dogrulanir_ve_bos_eposta_none_olur() {
        let req = MusteriEkleRequest {
            ad: "  Ahmet ".to_string(),
            soyad: " Yılmaz ".to_string(),
            tc_kimlik: " 12345678901 ".to_string(),
            telefon: " 05551112233 ".to_string(),
            dogum_tarihi: tarih(1995, 5, 10),
            e_mail: Some("   ".to_string()),
        };

        let musteri = req.dogrula(tarih(2026, 12, 29)).expect("dogrulama");
        assert_eq!(musteri.ad, "Ahmet");
        assert_eq!(musteri.soyad, "Yılmaz");
        assert_eq!(musteri.tc_kimlik, "12345678901");
        assert_eq!(musteri.telefon, "05551112233");
        assert_eq!(musteri.e_mail, None);
    }

    #[test]
    fn gecersiz_tc_ve_gelecek_dogum_tarihi_reddedilir() {
        let bugun = tarih(2026, 12, 29);

        let kisa_tc = MusteriEkleRequest {
            ad: "Ayşe".to_string(),
            soyad: "Demir".to_string(),
            tc_kimlik: "12345".to_string(),
            telefon: "05551112233".to_string(),
            dogum_tarihi: tarih(1990, 1, 1),
            e_mail: None,
        };
        assert!(kisa_tc.dogrula(bugun).is_err());

        let bugun_dogumlu = MusteriEkleRequest {
            ad: "Ayşe".to_string(),
            soyad: "Demir".to_string(),
            tc_kimlik: "12345678901".to_string(),
            telefon: "05551112233".to_string(),
            dogum_tarihi: bugun,
            e_mail: None,
        };
        assert!(bugun_dogumlu.dogrula(bugun).is_err());
    }

    #[test]
    fn tc_kimlik_maskelenir() {
        assert_eq!(maskele_tc("12345678901"), "123********");
        assert_eq!(maskele_tc("123"), "123");

        let musteri = Musteri::new(
            1,
            "Ali".to_string(),
            "Kaya".to_string(),
            "98765432100".to_string(),
            "05001112233".to_string(),
            tarih(1988, 3, 20),
            None,
        );
        assert_eq!(musteri.maskeli_tc(), "987********");
    }
}
