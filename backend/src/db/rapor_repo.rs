use crate::db::Db;
use crate::models::{OdaDurum, OdaDurumOzeti};
use sqlx::mysql::MySqlPool;

impl Db {
    pub async fn bugun_giris_yapacak_rez_sayisi(pool:&MySqlPool) -> Result<i64, sqlx::Error> {
        let sql = r#"
            SELECT COUNT(*) FROM rezervasyon
            WHERE giris_tarihi = CURDATE()
                AND durum NOT IN ('Iptal', 'İptal')
        "#;

        let sonuc:i64 = sqlx::query_scalar(sql)
            .fetch_one(pool)
            .await?;

        Ok(sonuc)
    }

    pub async fn bugun_giris_yapacak_insan_sayisi(pool:&MySqlPool) -> Result<i64, sqlx::Error> {
        let sql = r#"
            SELECT COUNT(DISTINCT r.rezervasyon_id) + COUNT(rm.musteri_id)
            FROM rezervasyon r 
            LEFT JOIN rezervasyon_misafir rm ON r.rezervasyon_id = rm.rezervasyon_id
            WHERE r.giris_tarihi = CURDATE()
                AND r.durum = 'Onaylandi'
        "#;
        
        let sonuc = sqlx::query_scalar(sql)
        .fetch_one(pool)
        .await?;

        Ok(sonuc)
    }

    pub async fn bugun_cikis_yapacak_oda_sayisi(pool:&MySqlPool) -> Result<i64, sqlx::Error> {
        let sql = r#"
            SELECT COUNT(*) FROM rezervasyon
            WHERE cikis_tarihi = CURDATE()
                AND durum = 'Aktif'
            "#;

        let sonuc = sqlx::query_scalar(sql)
            .fetch_one(pool)
            .await?;

        Ok(sonuc)
    }

    pub async fn bugun_cikis_yapacak_insan_sayisi(pool:&MySqlPool) -> Result<i64, sqlx::Error> {
        let sql = r#"
            SELECT COUNT(DISTINCT r.rezervasyon_id) + COUNT(rm.musteri_id)
            FROM rezervasyon r
            LEFT JOIN rezervasyon_misafir rm ON r.rezervasyon_id = rm.rezervasyon_id
            WHERE r.cikis_tarihi = CURDATE()
                AND r.durum = 'Aktif'
        "#;

        let sonuc = sqlx::query_scalar(sql)
            .fetch_one(pool)
            .await?;

        Ok(sonuc)
    }

    pub async fn toplam_odenen_ciro_getir(pool:&MySqlPool) -> Result<rust_decimal::Decimal, sqlx::Error> {
        let sql = r#"
            SELECT COALESCE(SUM(toplam_ucret), 0)
            FROM rezervasyon 
            WHERE odendi_mi = 1
                AND durum != 'Iptal' AND durum != 'İptal'
        "#;

        let sonuc = sqlx::query_scalar(sql)
        .fetch_one(pool)
        .await?;

        Ok(sonuc)
    }

    pub async fn oda_durum_ozeti(pool: &MySqlPool) -> Result<OdaDurumOzeti, sqlx::Error> {
        let rows: Vec<(String, i64)> = sqlx::query_as(
            r#"
            SELECT COALESCE(oda_durum, 'Müsait') AS durum, COUNT(*) AS sayi
            FROM odalar
            GROUP BY COALESCE(oda_durum, 'Müsait')
            "#,
        )
        .fetch_all(pool)
        .await?;

        let mut ozet = OdaDurumOzeti::default();
        for (durum, sayi) in rows {
            ozet.toplam += sayi;
            match OdaDurum::parse(&durum).unwrap_or(OdaDurum::Bakimda) {
                OdaDurum::Musait => ozet.musait += sayi,
                OdaDurum::Dolu => ozet.dolu += sayi,
                OdaDurum::Temizlenecek => ozet.temizlenecek += sayi,
                OdaDurum::Bakimda => ozet.bakimda += sayi,
            }
        }

        Ok(ozet)
    }
}
