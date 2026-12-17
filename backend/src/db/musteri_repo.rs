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

    pub async fn tum_musterileri_getir(
        pool: &MySqlPool,
        arama: Option<&str>,
    ) -> Result<Vec<Musteri>, sqlx::Error> {
        match arama.map(str::trim).filter(|s| !s.is_empty()) {
            Some(q) => {
                let pattern = format!("%{}%", q);
                let sql = r#"
                    SELECT musteri_id, ad, soyad, tc_kimlik, telefon, dogum_tarihi, e_mail
                    FROM musteri
                    WHERE ad LIKE ?
                       OR soyad LIKE ?
                       OR tc_kimlik LIKE ?
                       OR telefon LIKE ?
                       OR COALESCE(e_mail, '') LIKE ?
                    ORDER BY musteri_id DESC
                "#;

                sqlx::query_as::<_, Musteri>(sql)
                    .bind(&pattern)
                    .bind(&pattern)
                    .bind(&pattern)
                    .bind(&pattern)
                    .bind(&pattern)
                    .fetch_all(pool)
                    .await
            }
            None => {
                let sql = r#"
                    SELECT musteri_id, ad, soyad, tc_kimlik, telefon, dogum_tarihi, e_mail
                    FROM musteri
                    ORDER BY musteri_id DESC
                "#;

                sqlx::query_as::<_, Musteri>(sql).fetch_all(pool).await
            }
        }
    }

    pub async fn musteri_ekle_ve_id_getir(
        pool: &MySqlPool,
        m: &Musteri,
    ) -> Result<i32, sqlx::Error> {
        let sql = r#"
            INSERT INTO musteri(ad, soyad, tc_kimlik, telefon, dogum_tarihi, e_mail)
            VALUES(?, ?, ?, ?, ?, ?)
        "#;

        let sonuc = sqlx::query(sql)
            .bind(&m.ad)
            .bind(&m.soyad)
            .bind(&m.tc_kimlik)
            .bind(&m.telefon)
            .bind(&m.dogum_tarihi)
            .bind(&m.e_mail)
            .execute(pool)
            .await?;

        Ok(sonuc.last_insert_id() as i32)
    }
}
