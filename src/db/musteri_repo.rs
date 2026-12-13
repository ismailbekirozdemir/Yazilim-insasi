use crate::db::Db;
use crate::models::Musteri;
use sqlx::mysql::MySqlPool;

impl Db {
    pub async fn musteri_ekle(pool:&MySqlPool, m:&Musteri) -> Result<(), sqlx::Error> {
        let sql = r#"
            INSERT INTO musteri(ad, soyad, tc_kimlik, telefon, dogum_tarihi, e_mail)
            VALUES(?, ?, ?, ?, ?, ?)
        "#;

        sqlx::query(sql)
            .bind(&m.ad)
            .bind(&m.soyad)
            .bind(&m.tc_kimlik)
            .bind(&m.telefon)
            .bind(&m.dogum_tarihi)
            .bind(&m.e_mail)
            .execute(pool)
            .await?;

        Ok(())
    }

    pub async fn musteri_id_getir_tc_ile(pool:&MySqlPool, tc_kimlik:&str) -> Result<Option<i32>, sqlx::Error> {
        let sql = r#"
            SELECT musteri_id FROM musteri WHERE tc_kimlik = ?
        "#;
        
        let kayit = sqlx::query_scalar::<_, i32>(sql)
            .bind(&tc_kimlik)
            .fetch_optional(pool)
            .await?;

        Ok(kayit)
    }

    pub async fn musteri_ad_soyad_getir(pool:&MySqlPool, musteri_id:&i32) -> Result<Option<String>, sqlx::Error> {
        let sql = r#"
            SELECT CONCAT(ad, ' ', soyad) FROM musteri WHERE musteri_id = ?
        "#;

        let kayit = sqlx::query_scalar::<_, String>(sql)
            .bind(&musteri_id)
            .fetch_optional(pool)
            .await?;

        Ok(kayit)
    }
}
