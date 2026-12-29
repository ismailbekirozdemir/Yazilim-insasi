pub mod admin;
pub mod durum;
pub mod fatura;
pub mod musteri;
pub mod oda;
pub mod rapor;
pub mod rezervasyon;

pub use admin::{Admin, AdminInfo, LoginRequest};
pub use durum::{OdaDurum, OdemeYontemi, RezervasyonDurum};
pub use fatura::{Fatura, FaturaDetay, FaturaKesRequest};
pub use musteri::{Musteri, MusteriEkleRequest};
pub use oda::{OdaBilgisi, OdaDurumRequest, OdaEkleRequest, OdaMusaitlikQuery, Odalar};
pub use rapor::{DashboardRapor, OdaDurumOzeti};
pub use rezervasyon::{
    BorcBilgisi, MisafirEkleRequest, Rezervasyon, RezervasyonDetay, RezervasyonEkleRequest,
};
