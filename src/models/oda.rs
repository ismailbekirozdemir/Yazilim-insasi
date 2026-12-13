use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Odalar{
    pub oda_kapasite:i32,
    pub oda_id:i32,
    pub oda_no:String,
    pub oda_durum:Option<String>
}

impl Odalar{
    pub fn new(
        oda_kapasite:i32,
        oda_id:i32,
        oda_no:String,
        oda_durum:Option<String>
    ) -> Self{
        Self{
            oda_kapasite,
            oda_id,
            oda_no,
            oda_durum
        }
    }
}

#[derive(Debug, FromRow)]
pub struct OdaBilgisi{
    pub oda_id:i32,
    pub oda_kapasite:i32,
    pub oda_no:String,
    pub oda_durum:String,
}