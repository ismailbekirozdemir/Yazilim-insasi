use crate::db::Db;
use crate::error::AppError;
use crate::models::{OdaBilgisi, OdaDurum, Odalar};
use chrono::NaiveDate;
use sqlx::mysql::MySqlPool;

impl Db {
    pub async fn oda_ekle(pool:&MySqlPool, o:&Odalar) -> Result<(), sqlx::Error> {
        let sql = r#"
            INSERT INTO odalar(oda_no, oda_kapasite)
            VALUES(?,?)
        "#;

        sqlx::query(sql)
            .bind(&o.oda_no)
            .bind(&o.oda_kapasite)
            .execute(pool)
            .await?;

        Ok(())
    }

    pub async fn oda_musait_mi(
        pool: &MySqlPool,
        oda_id: &i32,
        yeni_giris: &NaiveDate,
        yeni_cikis: &NaiveDate,
        haric_tutulacak_rez_id: &Option<i32>,
    ) -> Result<bool, sqlx::Error> {
        let cakisan_sayisi: i64 = match haric_tutulacak_rez_id {
            Some(haric_id) => {
                sqlx::query_scalar(
                    r#"
                    SELECT COUNT(*)
                    FROM rezervasyon
                    WHERE oda_id = ?
                      AND rezervasyon_id != ?
                      AND durum NOT IN ('İptal', 'Iptal', 'Tamamlandı', 'Tamamlandi')
                      AND giris_tarihi < ?
                      AND cikis_tarihi > ?
                    "#,
                )
                .bind(oda_id)
                .bind(haric_id)
                .bind(yeni_cikis)
                .bind(yeni_giris)
                .fetch_one(pool)
                .await?
            }
            None => {
                sqlx::query_scalar(
                    r#"
                    SELECT COUNT(*)
                    FROM rezervasyon
                    WHERE oda_id = ?
                      AND durum NOT IN ('İptal', 'Iptal', 'Tamamlandı', 'Tamamlandi')
                      AND giris_tarihi < ?
                      AND cikis_tarihi > ?
                    "#,
                )
                .bind(oda_id)
                .bind(yeni_cikis)
                .bind(yeni_giris)
                .fetch_one(pool)
                .await?
            }
        };

        Ok(cakisan_sayisi == 0)
    }

    pub async fn oda_durum_duzenle(pool:&MySqlPool, durum:&str, telefon:&str) -> Result<bool, sqlx::Error> {
        let sql = r#"
            UPDATE odalar o
            JOIN (
                SELECT r.oda_id
                    FROM rezervasyon r
                    JOIN musteri m ON r.musteri_id = m.musteri_id
                    WHERE m.telefon = ?
                    AND r.durum NOT IN ('Iptal', 'İptal')
                    ORDER BY r.rezervasyon_id DESC
                    LIMIT 1
               ) son_rez ON o.oda_id = son_rez.oda_id
               SET o.oda_durum = ?
           "#;

           let sonuc = sqlx::query(sql)
               .bind(telefon) // Dikkat: SQL'de ilk '?' artık telefon
               .bind(durum)   // İkinci '?' artık durum
               .execute(pool)
               .await?;

           // Gerçekten bir satır güncellendiyse true, eşleşen kayıt yoksa false döner
           Ok(sonuc.rows_affected() > 0)
    }

    pub async fn oda_id_getir(pool:&MySqlPool, oda_no:&str) -> Result<Option<i32>, sqlx::Error> {
        let sql = r#"
            SELECT oda_id FROM odalar WHERE oda_no = ?
        "#;
        
        let kayit = sqlx::query_scalar::<_, i32>(sql)
            .bind(oda_no)
            .fetch_optional(pool)
            .await?;

        Ok(kayit)
    }

    pub async fn oda_durum_duzenle_oda_no_ile(pool:&MySqlPool, durum:&str, oda_no:&str) -> Result<(), sqlx::Error> {
        let sql = r#"
            UPDATE odalar SET oda_durum = ? WHERE oda_no = ?
        "#;

        sqlx::query(sql)
            .bind(durum)
            .bind(oda_no)
            .execute(pool)
            .await?;

        Ok(())        
    }

    pub async fn temizlik_tamamlandi(pool: &MySqlPool, oda_no: &str) -> Result<(), AppError> {
        let mut tx = pool.begin().await?;

        let oda = sqlx::query_as::<_, (i32, String)>(
            r#"
            SELECT oda_id, COALESCE(oda_durum, 'Müsait')
            FROM odalar
            WHERE oda_no = ?
            FOR UPDATE
            "#,
        )
        .bind(oda_no)
        .fetch_optional(&mut *tx)
        .await?;

        let Some((oda_id, mevcut_durum)) = oda else {
            return Err(AppError::NotFound(format!(
                "{} numaralı bir oda sistemde bulunamadı.",
                oda_no
            )));
        };

        let durum = OdaDurum::parse(&mevcut_durum)?;
        if !durum.temizlenebilir_mi() {
            return Err(AppError::BadRequest(
                "Bu oda temizlik bekleyen odalar arasında değil.".to_string(),
            ));
        }

        sqlx::query("UPDATE odalar SET oda_durum = ? WHERE oda_id = ?")
            .bind(OdaDurum::Musait.as_str())
            .bind(oda_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn oda_durum_duzenle_id_ile(
        pool: &MySqlPool,
        oda_id: i32,
        durum: &str,
    ) -> Result<bool, sqlx::Error> {
        let sonuc = sqlx::query("UPDATE odalar SET oda_durum = ? WHERE oda_id = ?")
            .bind(durum)
            .bind(oda_id)
            .execute(pool)
            .await?;

        Ok(sonuc.rows_affected() > 0)
    }

    pub async fn tum_odalari_getir(pool:&MySqlPool) -> Result<Vec<OdaBilgisi>, sqlx::Error>{
        let sql = r#"
            SELECT oda_id, oda_no, oda_kapasite, oda_durum 
            FROM odalar ORDER BY oda_no ASC
        "#;

        let sonuc = sqlx::query_as::<_, OdaBilgisi>(sql)
            .fetch_all(pool)
            .await?;

        Ok(sonuc)
    }

    pub async fn musait_odalari_getir(
        pool: &MySqlPool,
        giris: &NaiveDate,
        cikis: &NaiveDate,
    ) -> Result<Vec<OdaBilgisi>, sqlx::Error> {
        let sql = r#"
            SELECT o.oda_id, o.oda_no, o.oda_kapasite, COALESCE(o.oda_durum, 'Müsait') AS oda_durum
            FROM odalar o
            WHERE COALESCE(o.oda_durum, 'Müsait') NOT IN ('Bakımda', 'Bakimda')
              AND NOT EXISTS (
                  SELECT 1
                  FROM rezervasyon r
                  WHERE r.oda_id = o.oda_id
                    AND r.durum NOT IN ('İptal', 'Iptal', 'Tamamlandı', 'Tamamlandi')
                    AND r.giris_tarihi < ?
                    AND r.cikis_tarihi > ?
              )
            ORDER BY o.oda_no ASC
        "#;

        let sonuc = sqlx::query_as::<_, OdaBilgisi>(sql)
            .bind(cikis)
            .bind(giris)
            .fetch_all(pool)
            .await?;

        Ok(sonuc)
    }
}
