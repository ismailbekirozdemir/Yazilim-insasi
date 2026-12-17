use rust_decimal::Decimal;
use serde::Serialize;

#[derive(Debug, Serialize, Default)]
pub struct OdaDurumOzeti {
    pub toplam: i64,
    pub musait: i64,
    pub dolu: i64,
    pub temizlenecek: i64,
    pub bakimda: i64,
}

#[derive(Debug, Serialize)]
pub struct DashboardRapor {
    pub bugun_giris_rez: i64,
    pub bugun_giris_misafir: i64,
    pub bugun_cikis_oda: i64,
    pub bugun_cikis_misafir: i64,
    pub toplam_ciro: Decimal,
    pub oda_ozeti: OdaDurumOzeti,
}
