use crate::db::Db;
use crate::models::Admin;
use sqlx::mysql::MySqlPool;

impl Db {
    pub async fn admin_getir_kullanici_adi_ile(
        pool: &MySqlPool,
        kullanici_adi: &str,
    ) -> Result<Option<Admin>, sqlx::Error> {
        let sql = r#"
            SELECT admin_id, kullanici_adi, sifre_hash, ad_soyad
            FROM adminler
            WHERE kullanici_adi = ?
            LIMIT 1
        "#;

        let kayit = sqlx::query_as::<_, Admin>(sql)
            .bind(kullanici_adi)
            .fetch_optional(pool)
            .await?;

        Ok(kayit)
    }
}
