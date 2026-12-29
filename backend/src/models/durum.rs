use crate::error::AppError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OdaDurum {
    Musait,
    Dolu,
    Temizlenecek,
    Bakimda,
}

impl OdaDurum {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Musait => "Müsait",
            Self::Dolu => "Dolu",
            Self::Temizlenecek => "Temizlenecek",
            Self::Bakimda => "Bakımda",
        }
    }

    pub fn parse(deger: &str) -> Result<Self, AppError> {
        match deger.trim() {
            "Müsait" | "Musait" | "müsait" | "musait" => Ok(Self::Musait),
            "Dolu" | "dolu" => Ok(Self::Dolu),
            "Temizlenecek" | "temizlenecek" => Ok(Self::Temizlenecek),
            "Bakımda" | "Bakimda" | "bakımda" | "bakimda" => Ok(Self::Bakimda),
            _ => Err(AppError::BadRequest(
                "Geçersiz oda durumu. Geçerli değerler: Müsait, Dolu, Temizlenecek, Bakımda"
                    .to_string(),
            )),
        }
    }

    pub fn temizlenebilir_mi(self) -> bool {
        matches!(self, Self::Temizlenecek)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RezervasyonDurum {
    Onaylandi,
    Aktif,
    Tamamlandi,
    Iptal,
}

impl RezervasyonDurum {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Onaylandi => "Onaylandi",
            Self::Aktif => "Aktif",
            Self::Tamamlandi => "Tamamlandı",
            Self::Iptal => "İptal",
        }
    }

    pub fn parse(deger: &str) -> Result<Self, AppError> {
        match deger.trim() {
            "Onaylandi" | "Onaylandı" | "onaylandi" | "onaylandı" => Ok(Self::Onaylandi),
            "Aktif" | "aktif" => Ok(Self::Aktif),
            "Tamamlandı" | "Tamamlandi" | "tamamlandı" | "tamamlandi" => Ok(Self::Tamamlandi),
            "İptal" | "Iptal" | "iptal" | "ıptal" => Ok(Self::Iptal),
            _ => Err(AppError::BadRequest(
                "Geçersiz rezervasyon durumu. Geçerli değerler: Onaylandi, Aktif, Tamamlandı, İptal"
                    .to_string(),
            )),
        }
    }

    pub fn gecis_yapabilir_mi(self, hedef: Self) -> bool {
        matches!(
            (self, hedef),
            (Self::Onaylandi, Self::Aktif)
                | (Self::Aktif, Self::Tamamlandi)
                | (Self::Onaylandi | Self::Aktif, Self::Iptal)
        )
    }

    pub fn iptal_edilebilir_mi(self) -> bool {
        self.gecis_yapabilir_mi(Self::Iptal)
    }

    pub fn misafir_eklenebilir_mi(self) -> bool {
        matches!(self, Self::Onaylandi | Self::Aktif)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OdemeYontemi {
    Nakit,
    KrediKarti,
    HavaleEft,
}

impl OdemeYontemi {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Nakit => "Nakit",
            Self::KrediKarti => "Kredi Kartı",
            Self::HavaleEft => "Havale/EFT",
        }
    }

    pub fn parse(deger: &str) -> Result<Self, AppError> {
        match deger.trim() {
            "Nakit" | "nakit" => Ok(Self::Nakit),
            "Kredi Kartı" | "Kredi Karti" | "KrediKarti" | "kredi kartı" | "kredi karti"
            | "kredikarti" => Ok(Self::KrediKarti),
            "Havale/EFT" | "Havale-EFT" | "HavaleEft" | "Havale/Eft" | "Havale-Eft"
            | "havale/eft" | "havale-eft" | "havaleeft" => Ok(Self::HavaleEft),
            _ => Err(AppError::BadRequest(
                "Geçersiz ödeme yöntemi. Geçerli değerler: Nakit, Kredi Kartı, Havale/EFT"
                    .to_string(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oda_durum_parse_ve_temizlenebilir_mi() {
        assert_eq!(OdaDurum::parse("Musait").unwrap(), OdaDurum::Musait);
        assert_eq!(OdaDurum::parse("Müsait").unwrap().as_str(), "Müsait");
        assert_eq!(OdaDurum::parse("Bakimda").unwrap(), OdaDurum::Bakimda);
        assert_eq!(OdaDurum::Bakimda.as_str(), "Bakımda");
        assert!(OdaDurum::Temizlenecek.temizlenebilir_mi());
        assert!(!OdaDurum::Dolu.temizlenebilir_mi());
        assert!(!OdaDurum::Musait.temizlenebilir_mi());
        assert!(OdaDurum::parse("Gecersiz").is_err());
    }

    #[test]
    fn rezervasyon_durum_gecis_matrisi() {
        assert_eq!(
            RezervasyonDurum::parse("Onaylandı").unwrap(),
            RezervasyonDurum::Onaylandi
        );
        assert_eq!(
            RezervasyonDurum::parse("Iptal").unwrap().as_str(),
            "İptal"
        );
        assert!(RezervasyonDurum::Onaylandi.gecis_yapabilir_mi(RezervasyonDurum::Aktif));
        assert!(RezervasyonDurum::Aktif.gecis_yapabilir_mi(RezervasyonDurum::Tamamlandi));
        assert!(RezervasyonDurum::Onaylandi.iptal_edilebilir_mi());
        assert!(RezervasyonDurum::Aktif.iptal_edilebilir_mi());
        assert!(!RezervasyonDurum::Tamamlandi.iptal_edilebilir_mi());
        assert!(!RezervasyonDurum::Iptal.gecis_yapabilir_mi(RezervasyonDurum::Aktif));
        assert!(RezervasyonDurum::Onaylandi.misafir_eklenebilir_mi());
        assert!(RezervasyonDurum::Aktif.misafir_eklenebilir_mi());
        assert!(!RezervasyonDurum::Tamamlandi.misafir_eklenebilir_mi());
    }

    #[test]
    fn odeme_yontemi_parse_ve_kanonik_deger() {
        assert_eq!(OdemeYontemi::parse("Nakit").unwrap(), OdemeYontemi::Nakit);
        assert_eq!(
            OdemeYontemi::parse("KrediKarti").unwrap().as_str(),
            "Kredi Kartı"
        );
        assert_eq!(
            OdemeYontemi::parse("Havale-EFT").unwrap().as_str(),
            "Havale/EFT"
        );
        assert!(OdemeYontemi::parse("Bitcoin").is_err());
    }
}
