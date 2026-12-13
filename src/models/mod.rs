pub mod fatura;
pub mod musteri;
pub mod oda;
pub mod rezervasyon;

pub use fatura::Fatura;
pub use musteri::Musteri;
pub use oda::{OdaBilgisi, Odalar};
pub use rezervasyon::{BorcBilgisi, Rezervasyon};