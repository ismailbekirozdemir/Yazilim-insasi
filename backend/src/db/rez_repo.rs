use crate::db::Db;
use crate::models::{
    BorcBilgisi, Fatura, FaturaDetay, Rezervasyon, RezervasyonDetay, RezervasyonEkleRequest,
};
use sqlx::mysql::MySqlPool;

impl Db {
    pub async fn rezervasyon_ekle(pool:&MySqlPool, r:&Rezervasyon) -> Result<(), sqlx::Error> {
        let sql = r#"
            INSERT INTO rezervasyon(
                musteri_id, oda_id, giris_tarihi, cikis_tarihi, toplam_ucret, odendi_mi
            )
            VALUES(?, ?, ?, ?, ?, ?)
        "#;

        sqlx::query(sql)
            .bind(&r.musteri_id)
            .bind(&r.oda_id)
            .bind(&r.giris_tarihi)
            .bind(&r.cikis_tarihi)
            .bind(&r.toplam_ucret)
            .bind(&r.odendi_mi)
            .execute(pool)
            .await?;

        Ok(())
    }

    pub async fn rezervasyon_getir_telefon_ile(pool:&MySqlPool, telefon:&str) -> Result<Option<Rezervasyon>, sqlx::Error> {
        let sql = r#"
            SELECT r.rezervasyon_id, r.musteri_id, r.oda_id, r.giris_tarihi, r.cikis_tarihi, r.toplam_ucret, r.odendi_mi, r.durum
            FROM rezervasyon r
            JOIN musteri m ON r.musteri_id = m.musteri_id
            WHERE m.telefon = ?
                AND r.durum NOT IN ('Iptal', 'İptal')
            ORDER BY r.rezervasyon_id DESC
            LIMIT 1
        "#;

        let kayit = sqlx::query_as::<_, Rezervasyon>(sql)
            .bind(&telefon)
            .fetch_optional(pool)
            .await?;

        Ok(kayit)
    }

    pub async fn musteri_misafir_ekle(pool:&MySqlPool, musteri_id:&i32, rezervasyon_id:&i32) -> Result<(), sqlx::Error> {
        let sql = r#"
            INSERT INTO rezervasyon_misafir(rezervasyon_id, musteri_id)
            VALUES(?, ?)
        "#;

        sqlx::query(sql)
            .bind(&rezervasyon_id)
            .bind(&musteri_id)
            .execute(pool)
            .await?;

        Ok(())
    }

    pub async fn fatura_kes(pool:&MySqlPool, f:&Fatura) -> Result<(), sqlx::Error> {
        let sql = r#"
            INSERT INTO fatura(
                rezervasyon_id,
                fatura_basligi,
                vergi_no,
                fatura_adresi,
                toplam_tutar,
                odeme_yontemi
            )
            VALUES(?, ?, ?, ?, ?, ?)
        "#;

        sqlx::query(sql)
            .bind(&f.rezervasyon_id)
            .bind(&f.fatura_basligi)
            .bind(&f.vergi_no)
            .bind(&f.fatura_adresi)
            .bind(&f.toplam_tutar)
            .bind(&f.odeme_yontemi)
            .execute(pool)
            .await?;

        Ok(())
    } 

    pub async fn fatura_goruntule(pool:&MySqlPool, telefon:&str) -> Result<Option<Fatura>, sqlx::Error> {
        let sql = r#"
            SELECT f.fatura_id,
                f.rezervasyon_id,
                f.fatura_basligi,
                f.vergi_no, 
                f.fatura_adresi, 
                f.toplam_tutar, 
                f.fatura_tarihi, 
                f.odeme_yontemi

                FROM fatura f
                JOIN rezervasyon r ON f.rezervasyon_id = r.rezervasyon_id
                JOIN musteri m ON r.musteri_id = m.musteri_id
                WHERE m.telefon = ?
                ORDER BY f.fatura_id DESC
                LIMIT 1
        "#;

        let kayit = sqlx::query_as::<_, Fatura>(sql)
            .bind(&telefon)
            .fetch_optional(pool)
            .await?;

        Ok(kayit)
    }

    pub async fn aktif_rezervasyon_id_getir_tc_ile(
        pool:&MySqlPool, 
        tc_kimlik:&String
    ) -> Result<Option<i32>, sqlx::Error> {
        let sql = r#"
            SELECT r.rezervasyon_id
            FROM rezervasyon r
            JOIN musteri m ON r.musteri_id = m.musteri_id
            WHERE m.tc_kimlik = ?
                AND r.durum NOT IN ('Iptal', 'İptal')
            ORDER BY r.giris_tarihi DESC 
            LIMIT 1
        "#;

        let kayit = sqlx::query_scalar::<_, i32>(sql)
            .bind(tc_kimlik)
            .fetch_optional(pool)
            .await?;

        Ok(kayit)
    }

    pub async fn musteri_giris_yapti(pool:&MySqlPool, telefon:&str) -> Result<bool, sqlx::Error> {
        let mut tx = pool.begin().await?;
        
        let kayit = sqlx::query_as::<_, (i32, i32)>(
            r#"
            SELECT r.rezervasyon_id, r.oda_id
            FROM rezervasyon r
            JOIN musteri m ON r.musteri_id = m.musteri_id
            WHERE m.telefon = ? AND r.durum = 'Onaylandi'
            ORDER BY r.rezervasyon_id DESC
            LIMIT 1
            "#,
        )
        .bind(telefon)
        .fetch_optional(&mut *tx) // İlk mesajda konuştuğumuz: Varsa Some((rez_id, oda_id)), yoksa None!
        .await?;

    // Eğer böyle bir rezervasyon yoksa hiç uğraşma, direkt false dön
        let Some((rezervasyon_id, oda_id)) = kayit else {
            return Ok(false);
        };

    // 2. ADIM: Elimizde artık direkt ID'ler var! Dümdüz UPDATE atıyoruz.
        sqlx::query("UPDATE rezervasyon SET durum = 'Aktif' WHERE rezervasyon_id = ?")
            .bind(rezervasyon_id)
            .execute(&mut *tx)
            .await?;

        sqlx::query("UPDATE odalar SET oda_durum = 'Dolu' WHERE oda_id = ?")
            .bind(oda_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(true)
    }

    pub async fn musteri_cikis_yapti(pool:&MySqlPool, telefon:&str) -> Result<bool, sqlx::Error> {
        let mut tx = pool.begin().await?;
        
        let kayit = sqlx::query_as::<_, (i32, i32)>(
            r#"
            SELECT r.rezervasyon_id, r.oda_id
            FROM rezervasyon r
            JOIN musteri m ON r.musteri_id = m.musteri_id
            WHERE m.telefon = ? AND r.durum = 'Aktif'
            ORDER BY r.rezervasyon_id DESC
            LIMIT 1
            "#,
        )
        .bind(telefon)
        .fetch_optional(&mut *tx) // İlk mesajda konuştuğumuz: Varsa Some((rez_id, oda_id)), yoksa None!
        .await?;

        let Some((rezervasyon_id, oda_id)) = kayit else{
            return Ok(false);
        };

        sqlx::query("UPDATE rezervasyon SET durum = 'Tamamlandı' WHERE rezervasyon_id = ?")
            .bind(rezervasyon_id)
            .execute(&mut *tx)
            .await?;

        sqlx::query("UPDATE odalar SET oda_durum = 'Temizlenecek' WHERE oda_id = ?")
            .bind(oda_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(true)
    }

    pub async fn gecikmis_cikislari_kapat(pool:&MySqlPool) -> Result<u64, sqlx::Error> {
        let mut tx = pool.begin().await?;

        let rez_sonuc = sqlx::query(
            r#"
            UPDATE rezervasyon 
            SET durum = 'Tamamlandı'
            WHERE durum = 'Aktif' AND cikis_tarihi < CURDATE()
            "#,
        )
        .execute(&mut *tx)
        .await?;

        if rez_sonuc.rows_affected() > 0 {
            sqlx::query(
                r#"
                UPDATE odalar 
                SET oda_durum = 'Temizlenecek'
                WHERE oda_durum = 'Dolu'
                 AND oda_id IN (
                    SELECT oda_id
                    FROM rezervasyon
                    WHERE durum = 'Tamamlandı' AND cikis_tarihi < CURDATE()
                )
                "#
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        Ok(rez_sonuc.rows_affected())
    }

    pub async fn rez_iptal(pool: &MySqlPool, telefon: &str) -> Result<bool, sqlx::Error> {
        let mut tx = pool.begin().await?;

        let kayit = sqlx::query_as::<_, (i32, i32)>(
            r#"
            SELECT r.rezervasyon_id, r.oda_id
            FROM rezervasyon r
            JOIN musteri m ON r.musteri_id = m.musteri_id
            WHERE m.telefon = ?
              AND r.durum NOT IN ('İptal', 'Iptal', 'Tamamlandı')
            ORDER BY r.rezervasyon_id DESC
            LIMIT 1
            "#,
        )
        .bind(telefon)
        .fetch_optional(&mut *tx)
        .await?;

        let Some((rez_id, oda_id)) = kayit else {
            return Ok(false);
        };

        sqlx::query("UPDATE rezervasyon SET durum = 'İptal' WHERE rezervasyon_id = ?")
            .bind(rez_id)
            .execute(&mut *tx)
            .await?;

        sqlx::query(
            r#"
            UPDATE odalar
            SET oda_durum = 'Müsait'
            WHERE oda_id = ?
              AND oda_durum = 'Dolu'
              AND NOT EXISTS (
                  SELECT 1 FROM rezervasyon
                  WHERE oda_id = ? AND durum = 'Aktif'
              )
            "#,
        )
        .bind(oda_id)
        .bind(oda_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(true)
    }

    pub async fn odendi_mi(pool:&MySqlPool, telefon:&str) -> Result<bool, sqlx::Error> {
        let sql = r#"
            SELECT r.odendi_mi
            FROM rezervasyon r 
            JOIN musteri m ON r.musteri_id = m.musteri_id
            WHERE m.telefon = ?
                AND r.durum NOT IN ('Iptal', 'İptal')
            ORDER BY r.rezervasyon_id DESC 
            LIMIT 1
        "#;
    
        let kayit = sqlx::query_scalar::<_, bool>(sql)
            .bind(telefon)
            .fetch_optional(pool)
            .await?;

        Ok(kayit.unwrap_or(false))
    }

    pub async fn borc_ode(pool:&MySqlPool, telefon:&str) -> Result<u64, sqlx::Error> {
        let sql = r#"
            UPDATE rezervasyon 
            SET odendi_mi = TRUE
            WHERE musteri_id = (
                SELECT musteri_id
                FROM musteri 
                WHERE telefon = ?
            )
            AND durum NOT IN ('Iptal', 'İptal')
            AND odendi_mi = 0
        "#;

        let sonuc = sqlx::query(sql)
            .bind(telefon)
            .execute(pool)
            .await?;

        Ok(sonuc.rows_affected())
    }

    pub async fn borc_goruntule(pool:&MySqlPool, telefon:&str) -> Result<Vec<BorcBilgisi>, sqlx::Error> {
        let sql = r#"
            SELECT r.toplam_ucret, r.rezervasyon_id,
                m.ad, m.soyad
            FROM rezervasyon r 
            JOIN musteri m ON r.musteri_id = m.musteri_id
            WHERE m.telefon = ?
                AND r.durum NOT IN ('Iptal', 'İptal')
                AND r.odendi_mi = 0
        "#;

        let sonuc = sqlx::query_as::<_, BorcBilgisi>(sql)
            .bind(telefon)
            .fetch_all(pool)
            .await?;

        Ok(sonuc)
    }

    pub async fn tum_rezervasyonlari_getir(
        pool: &MySqlPool,
        durum_filtre: Option<&str>,
    ) -> Result<Vec<RezervasyonDetay>, sqlx::Error> {
        match durum_filtre.map(str::trim).filter(|s| !s.is_empty()) {
            Some(durum) => {
                let sql = r#"
                    SELECT
                        r.rezervasyon_id,
                        r.musteri_id,
                        CONCAT(m.ad, ' ', m.soyad) AS musteri_ad_soyad,
                        m.telefon AS musteri_telefon,
                        r.oda_id,
                        o.oda_no,
                        r.giris_tarihi,
                        r.cikis_tarihi,
                        r.toplam_ucret,
                        r.odendi_mi,
                        r.durum
                    FROM rezervasyon r
                    JOIN musteri m ON r.musteri_id = m.musteri_id
                    JOIN odalar o ON r.oda_id = o.oda_id
                    WHERE r.durum = ?
                    ORDER BY r.rezervasyon_id DESC
                "#;

                sqlx::query_as::<_, RezervasyonDetay>(sql)
                    .bind(durum)
                    .fetch_all(pool)
                    .await
            }
            None => {
                let sql = r#"
                    SELECT
                        r.rezervasyon_id,
                        r.musteri_id,
                        CONCAT(m.ad, ' ', m.soyad) AS musteri_ad_soyad,
                        m.telefon AS musteri_telefon,
                        r.oda_id,
                        o.oda_no,
                        r.giris_tarihi,
                        r.cikis_tarihi,
                        r.toplam_ucret,
                        r.odendi_mi,
                        r.durum
                    FROM rezervasyon r
                    JOIN musteri m ON r.musteri_id = m.musteri_id
                    JOIN odalar o ON r.oda_id = o.oda_id
                    ORDER BY r.rezervasyon_id DESC
                "#;

                sqlx::query_as::<_, RezervasyonDetay>(sql)
                    .fetch_all(pool)
                    .await
            }
        }
    }

    pub async fn rezervasyon_olustur_tam(
        pool: &MySqlPool,
        req: &RezervasyonEkleRequest,
    ) -> Result<i32, sqlx::Error> {
        let mut tx = pool.begin().await?;

        let res = sqlx::query(
            r#"
            INSERT INTO rezervasyon(
                musteri_id, oda_id, giris_tarihi, cikis_tarihi, toplam_ucret, odendi_mi
            )
            VALUES(?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(req.musteri_id)
        .bind(req.oda_id)
        .bind(req.giris_tarihi)
        .bind(req.cikis_tarihi)
        .bind(req.toplam_ucret)
        .bind(req.odendi_mi.unwrap_or(false))
        .execute(&mut *tx)
        .await?;

        let rez_id = res.last_insert_id() as i32;

        if let Some(misafirler) = &req.ek_misafir_idler {
            for misafir_id in misafirler {
                if *misafir_id != req.musteri_id {
                    sqlx::query(
                        "INSERT IGNORE INTO rezervasyon_misafir(rezervasyon_id, musteri_id) VALUES(?, ?)",
                    )
                    .bind(rez_id)
                    .bind(misafir_id)
                    .execute(&mut *tx)
                    .await?;
                }
            }
        }

        tx.commit().await?;
        Ok(rez_id)
    }

    pub async fn rezervasyon_giris_yapti_id_ile(
        pool: &MySqlPool,
        rez_id: i32,
    ) -> Result<bool, sqlx::Error> {
        let mut tx = pool.begin().await?;

        let oda_id: Option<i32> = sqlx::query_scalar(
            "SELECT oda_id FROM rezervasyon WHERE rezervasyon_id = ? AND durum = 'Onaylandi' LIMIT 1",
        )
        .bind(rez_id)
        .fetch_optional(&mut *tx)
        .await?;

        let Some(oda_id) = oda_id else {
            return Ok(false);
        };

        sqlx::query("UPDATE rezervasyon SET durum = 'Aktif' WHERE rezervasyon_id = ?")
            .bind(rez_id)
            .execute(&mut *tx)
            .await?;

        sqlx::query("UPDATE odalar SET oda_durum = 'Dolu' WHERE oda_id = ?")
            .bind(oda_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(true)
    }

    pub async fn rezervasyon_cikis_yapti_id_ile(
        pool: &MySqlPool,
        rez_id: i32,
    ) -> Result<bool, sqlx::Error> {
        let mut tx = pool.begin().await?;

        let oda_id: Option<i32> = sqlx::query_scalar(
            "SELECT oda_id FROM rezervasyon WHERE rezervasyon_id = ? AND durum = 'Aktif' LIMIT 1",
        )
        .bind(rez_id)
        .fetch_optional(&mut *tx)
        .await?;

        let Some(oda_id) = oda_id else {
            return Ok(false);
        };

        sqlx::query("UPDATE rezervasyon SET durum = 'Tamamlandı' WHERE rezervasyon_id = ?")
            .bind(rez_id)
            .execute(&mut *tx)
            .await?;

        sqlx::query("UPDATE odalar SET oda_durum = 'Temizlenecek' WHERE oda_id = ?")
            .bind(oda_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(true)
    }

    pub async fn rezervasyon_iptal_id_ile(
        pool: &MySqlPool,
        rez_id: i32,
    ) -> Result<bool, sqlx::Error> {
        let mut tx = pool.begin().await?;

        let oda_id: Option<i32> = sqlx::query_scalar(
            "SELECT oda_id FROM rezervasyon WHERE rezervasyon_id = ? AND durum NOT IN ('İptal', 'Iptal', 'Tamamlandı') LIMIT 1",
        )
        .bind(rez_id)
        .fetch_optional(&mut *tx)
        .await?;

        let Some(oda_id) = oda_id else {
            return Ok(false);
        };

        sqlx::query("UPDATE rezervasyon SET durum = 'İptal' WHERE rezervasyon_id = ?")
            .bind(rez_id)
            .execute(&mut *tx)
            .await?;

        sqlx::query(
            r#"
            UPDATE odalar
            SET oda_durum = 'Müsait'
            WHERE oda_id = ?
              AND oda_durum = 'Dolu'
              AND NOT EXISTS (
                  SELECT 1 FROM rezervasyon
                  WHERE oda_id = ? AND durum = 'Aktif'
              )
            "#,
        )
        .bind(oda_id)
        .bind(oda_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(true)
    }

    pub async fn borc_ode_id_ile(pool: &MySqlPool, rez_id: i32) -> Result<bool, sqlx::Error> {
        let sonuc = sqlx::query(
            r#"
            UPDATE rezervasyon
            SET odendi_mi = TRUE
            WHERE rezervasyon_id = ?
              AND durum NOT IN ('Iptal', 'İptal')
              AND odendi_mi = 0
            "#,
        )
        .bind(rez_id)
        .execute(pool)
        .await?;

        Ok(sonuc.rows_affected() > 0)
    }

    pub async fn tum_borclari_getir(
        pool: &MySqlPool,
        telefon: Option<&str>,
    ) -> Result<Vec<BorcBilgisi>, sqlx::Error> {
        match telefon.map(str::trim).filter(|s| !s.is_empty()) {
            Some(tel) => Db::borc_goruntule(pool, tel).await,
            None => {
                let sql = r#"
                    SELECT COALESCE(r.toplam_ucret, 0) AS toplam_ucret, r.rezervasyon_id,
                           m.ad, m.soyad
                    FROM rezervasyon r
                    JOIN musteri m ON r.musteri_id = m.musteri_id
                    WHERE r.durum NOT IN ('Iptal', 'İptal')
                      AND COALESCE(r.odendi_mi, 0) = 0
                    ORDER BY r.rezervasyon_id DESC
                "#;

                sqlx::query_as::<_, BorcBilgisi>(sql).fetch_all(pool).await
            }
        }
    }

    pub async fn tum_faturalari_getir(pool: &MySqlPool) -> Result<Vec<FaturaDetay>, sqlx::Error> {
        let sql = r#"
            SELECT
                f.fatura_id,
                f.rezervasyon_id,
                f.fatura_basligi,
                f.vergi_no,
                f.fatura_adresi,
                f.odeme_yontemi,
                f.toplam_tutar,
                f.fatura_tarihi,
                CONCAT(m.ad, ' ', m.soyad) AS musteri_ad_soyad,
                m.telefon AS musteri_telefon,
                o.oda_no
            FROM fatura f
            JOIN rezervasyon r ON f.rezervasyon_id = r.rezervasyon_id
            JOIN musteri m ON r.musteri_id = m.musteri_id
            JOIN odalar o ON r.oda_id = o.oda_id
            ORDER BY f.fatura_id DESC
        "#;

        sqlx::query_as::<_, FaturaDetay>(sql).fetch_all(pool).await
    }

    pub async fn tum_odemeleri_getir(
        pool: &MySqlPool,
        telefon: Option<&str>,
    ) -> Result<Vec<RezervasyonDetay>, sqlx::Error> {
        match telefon.map(str::trim).filter(|s| !s.is_empty()) {
            Some(tel) => {
                let pattern = format!("%{}%", tel);
                let sql = r#"
                    SELECT
                        r.rezervasyon_id,
                        r.musteri_id,
                        CONCAT(m.ad, ' ', m.soyad) AS musteri_ad_soyad,
                        m.telefon AS musteri_telefon,
                        r.oda_id,
                        o.oda_no,
                        r.giris_tarihi,
                        r.cikis_tarihi,
                        r.toplam_ucret,
                        r.odendi_mi,
                        r.durum
                    FROM rezervasyon r
                    JOIN musteri m ON r.musteri_id = m.musteri_id
                    JOIN odalar o ON r.oda_id = o.oda_id
                    WHERE r.durum NOT IN ('Iptal', 'İptal')
                      AND m.telefon LIKE ?
                    ORDER BY r.rezervasyon_id DESC
                "#;

                sqlx::query_as::<_, RezervasyonDetay>(sql)
                    .bind(&pattern)
                    .fetch_all(pool)
                    .await
            }
            None => {
                let sql = r#"
                    SELECT
                        r.rezervasyon_id,
                        r.musteri_id,
                        CONCAT(m.ad, ' ', m.soyad) AS musteri_ad_soyad,
                        m.telefon AS musteri_telefon,
                        r.oda_id,
                        o.oda_no,
                        r.giris_tarihi,
                        r.cikis_tarihi,
                        r.toplam_ucret,
                        r.odendi_mi,
                        r.durum
                    FROM rezervasyon r
                    JOIN musteri m ON r.musteri_id = m.musteri_id
                    JOIN odalar o ON r.oda_id = o.oda_id
                    WHERE r.durum NOT IN ('Iptal', 'İptal')
                    ORDER BY r.rezervasyon_id DESC
                "#;

                sqlx::query_as::<_, RezervasyonDetay>(sql)
                    .fetch_all(pool)
                    .await
            }
        }
    }
}
