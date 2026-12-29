use crate::db::Db;
use crate::error::AppError;
use crate::models::{
    BorcBilgisi, CikisFaturaRequest, Fatura, FaturaDetay, FaturaKesRequest, HazirFatura, Musteri,
    OdaDurum, Rezervasyon, RezervasyonDetay, RezervasyonDurum, RezervasyonEkleRequest,
    RezervasyonMisafirOzeti,
    rezervasyon::{
        araliklar_cakisi_mi, dogrula_tarih_araligi, kapasite_yeterli_mi, toplam_ucret_hesapla,
    },
};
use chrono::{Local, NaiveDate};
use rust_decimal::Decimal;
use sqlx::mysql::MySqlPool;
use std::collections::HashSet;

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

    pub async fn gecikmis_cikislari_kapat(pool: &MySqlPool) -> Result<u64, sqlx::Error> {
        let mut tx = pool.begin().await?;

        let gecikmisler: Vec<(i32, i32)> = sqlx::query_as(
            r#"
            SELECT rezervasyon_id, oda_id
            FROM rezervasyon
            WHERE durum = 'Aktif' AND cikis_tarihi < CURDATE()
            FOR UPDATE
            "#,
        )
        .fetch_all(&mut *tx)
        .await?;

        let kapatilan = gecikmisler.len() as u64;

        for (rez_id, oda_id) in gecikmisler {
            sqlx::query("UPDATE rezervasyon SET durum = ? WHERE rezervasyon_id = ?")
                .bind(RezervasyonDurum::Tamamlandi.as_str())
                .bind(rez_id)
                .execute(&mut *tx)
                .await?;

            sqlx::query("SELECT oda_id FROM odalar WHERE oda_id = ? FOR UPDATE")
                .bind(oda_id)
                .fetch_optional(&mut *tx)
                .await?;

            sqlx::query(
                r#"
                UPDATE odalar
                SET oda_durum = ?
                WHERE oda_id = ?
                  AND oda_durum = 'Dolu'
                  AND NOT EXISTS (
                      SELECT 1
                      FROM rezervasyon
                      WHERE oda_id = ? AND durum = 'Aktif'
                  )
                "#,
            )
            .bind(OdaDurum::Temizlenecek.as_str())
            .bind(oda_id)
            .bind(oda_id)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(kapatilan)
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
    ) -> Result<i32, AppError> {
        let bugun = Local::now().date_naive();
        dogrula_tarih_araligi(req.giris_tarihi, req.cikis_tarihi, bugun, false)?;

        let toplam_ucret = match (req.gecelik_ucret, req.toplam_ucret) {
            (Some(gecelik), _) => {
                toplam_ucret_hesapla(gecelik, req.giris_tarihi, req.cikis_tarihi)?
            }
            (None, Some(toplam)) => {
                if toplam <= Decimal::ZERO {
                    return Err(AppError::BadRequest(
                        "Toplam ücret 0'dan büyük olmalıdır.".to_string(),
                    ));
                }
                toplam
            }
            (None, None) => {
                return Err(AppError::BadRequest(
                    "Gecelik ücret veya toplam ücret belirtilmelidir.".to_string(),
                ));
            }
        };

        let mut ek_misafirler = Vec::new();
        let mut gorulen_misafirler = HashSet::new();
        if let Some(misafirler) = &req.ek_misafir_idler {
            for &misafir_id in misafirler {
                if misafir_id == req.musteri_id {
                    return Err(AppError::BadRequest(
                        "Rezervasyon sahibi kendi rezervasyonuna ek misafir olarak eklenemez."
                            .to_string(),
                    ));
                }
                if !gorulen_misafirler.insert(misafir_id) {
                    return Err(AppError::Conflict(
                        "Aynı ek misafir bir rezervasyona birden fazla kez eklenemez.".to_string(),
                    ));
                }
                ek_misafirler.push(misafir_id);
            }
        }

        let mut tx = pool.begin().await?;

        let oda = sqlx::query_as::<_, (i32, String)>(
            r#"
            SELECT oda_kapasite, COALESCE(oda_durum, 'Müsait')
            FROM odalar
            WHERE oda_id = ?
            FOR UPDATE
            "#,
        )
        .bind(req.oda_id)
        .fetch_optional(&mut *tx)
        .await?;

        let Some((oda_kapasite, oda_durum_str)) = oda else {
            return Err(AppError::NotFound("Seçilen oda bulunamadı.".to_string()));
        };

        if OdaDurum::parse(&oda_durum_str)? == OdaDurum::Bakimda {
            return Err(AppError::Conflict(
                "Bakımdaki odaya rezervasyon oluşturulamaz.".to_string(),
            ));
        }

        if !kapasite_yeterli_mi(oda_kapasite, 0, ek_misafirler.len()) {
            return Err(AppError::Conflict(
                "Oda kapasitesi dolu, bu sayıda misafir eklenemez.".to_string(),
            ));
        }

        let musteri = sqlx::query_as::<_, (String, String)>(
            r#"
            SELECT CONCAT(ad, ' ', soyad), tc_kimlik
            FROM musteri
            WHERE musteri_id = ?
            "#,
        )
        .bind(req.musteri_id)
        .fetch_optional(&mut *tx)
        .await?;

        let Some((musteri_ad_soyad, musteri_tc)) = musteri else {
            return Err(AppError::NotFound(
                "Seçilen müşteri bulunamadı.".to_string(),
            ));
        };

        let aktif_tarihler: Vec<(NaiveDate, NaiveDate)> = sqlx::query_as(
            r#"
            SELECT giris_tarihi, cikis_tarihi
            FROM rezervasyon
            WHERE oda_id = ?
              AND durum NOT IN ('İptal', 'Iptal', 'Tamamlandı', 'Tamamlandi')
              AND giris_tarihi < ?
              AND cikis_tarihi > ?
            FOR UPDATE
            "#,
        )
        .bind(req.oda_id)
        .bind(req.cikis_tarihi)
        .bind(req.giris_tarihi)
        .fetch_all(&mut *tx)
        .await?;

        let cakisma_var = aktif_tarihler
            .iter()
            .any(|&(g, c)| araliklar_cakisi_mi(g, c, req.giris_tarihi, req.cikis_tarihi));
        if cakisma_var {
            return Err(AppError::Conflict(
                "Seçilen oda belirtilen tarih aralığında müsait değil.".to_string(),
            ));
        }

        let fatura_kes = req.fatura_kes.unwrap_or(false);
        let hazir_fatura = if fatura_kes {
            Some(HazirFatura::varsayilanlarla_doldur(
                req.fatura_basligi.as_deref(),
                req.vergi_no.as_deref(),
                req.fatura_adresi.as_deref(),
                req.odeme_yontemi.as_deref(),
                &musteri_ad_soyad,
                &musteri_tc,
            )?)
        } else {
            None
        };

        let odendi_mi = fatura_kes || req.odendi_mi.unwrap_or(false);

        let res = sqlx::query(
            r#"
            INSERT INTO rezervasyon(
                musteri_id, oda_id, giris_tarihi, cikis_tarihi, toplam_ucret, odendi_mi, durum
            )
            VALUES(?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(req.musteri_id)
        .bind(req.oda_id)
        .bind(req.giris_tarihi)
        .bind(req.cikis_tarihi)
        .bind(toplam_ucret)
        .bind(odendi_mi)
        .bind(RezervasyonDurum::Onaylandi.as_str())
        .execute(&mut *tx)
        .await?;

        let rez_id = res.last_insert_id() as i32;

        for misafir_id in ek_misafirler {
            sqlx::query("INSERT INTO rezervasyon_misafir(rezervasyon_id, musteri_id) VALUES(?, ?)")
                .bind(rez_id)
                .bind(misafir_id)
                .execute(&mut *tx)
                .await?;
        }

        if let Some(fatura) = hazir_fatura {
            sqlx::query(
                r#"
                INSERT INTO fatura(
                    rezervasyon_id,
                    fatura_basligi,
                    vergi_no,
                    fatura_adresi,
                    toplam_tutar,
                    odeme_yontemi
                )
                VALUES(?, ?, ?, ?, ?, ?)
                "#,
            )
            .bind(rez_id)
            .bind(&fatura.fatura_basligi)
            .bind(&fatura.vergi_no)
            .bind(&fatura.fatura_adresi)
            .bind(toplam_ucret)
            .bind(fatura.odeme_yontemi.as_str())
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(rez_id)
    }

    pub async fn rezervasyon_giris_yapti_id_ile(
        pool: &MySqlPool,
        rez_id: i32,
    ) -> Result<(), AppError> {
        let mut tx = pool.begin().await?;

        let kayit = sqlx::query_as::<_, (i32, String)>(
            r#"
            SELECT oda_id, COALESCE(durum, 'Onaylandi')
            FROM rezervasyon
            WHERE rezervasyon_id = ?
            FOR UPDATE
            "#,
        )
        .bind(rez_id)
        .fetch_optional(&mut *tx)
        .await?;

        let Some((oda_id, durum_str)) = kayit else {
            return Err(AppError::NotFound("Rezervasyon bulunamadı.".to_string()));
        };

        let durum = RezervasyonDurum::parse(&durum_str)?;
        if !durum.gecis_yapabilir_mi(RezervasyonDurum::Aktif) {
            return Err(AppError::BadRequest(
                "Giriş işlemi yapılamadı (rezervasyon 'Onaylandi' durumda olmalı).".to_string(),
            ));
        }

        sqlx::query("SELECT oda_id FROM odalar WHERE oda_id = ? FOR UPDATE")
            .bind(oda_id)
            .fetch_optional(&mut *tx)
            .await?;

        sqlx::query("UPDATE rezervasyon SET durum = ? WHERE rezervasyon_id = ?")
            .bind(RezervasyonDurum::Aktif.as_str())
            .bind(rez_id)
            .execute(&mut *tx)
            .await?;

        sqlx::query("UPDATE odalar SET oda_durum = ? WHERE oda_id = ?")
            .bind(OdaDurum::Dolu.as_str())
            .bind(oda_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn rezervasyon_cikis_yapti_id_ile(
        pool: &MySqlPool,
        rez_id: i32,
        fatura_req: &CikisFaturaRequest,
    ) -> Result<(), AppError> {
        let mut tx = pool.begin().await?;

        let kayit = sqlx::query_as::<_, (i32, String, Option<Decimal>, String, String)>(
            r#"
            SELECT
                r.oda_id,
                COALESCE(r.durum, 'Onaylandi'),
                r.toplam_ucret,
                CONCAT(m.ad, ' ', m.soyad),
                m.tc_kimlik
            FROM rezervasyon r
            JOIN musteri m ON r.musteri_id = m.musteri_id
            WHERE r.rezervasyon_id = ?
            FOR UPDATE
            "#,
        )
        .bind(rez_id)
        .fetch_optional(&mut *tx)
        .await?;

        let Some((oda_id, durum_str, toplam_ucret, musteri_ad_soyad, musteri_tc)) = kayit else {
            return Err(AppError::NotFound("Rezervasyon bulunamadı.".to_string()));
        };

        let durum = RezervasyonDurum::parse(&durum_str)?;
        if !durum.gecis_yapabilir_mi(RezervasyonDurum::Tamamlandi) {
            return Err(AppError::BadRequest(
                "Çıkış işlemi yapılamadı (rezervasyon 'Aktif' durumda olmalı).".to_string(),
            ));
        }

        sqlx::query("SELECT oda_id FROM odalar WHERE oda_id = ? FOR UPDATE")
            .bind(oda_id)
            .fetch_optional(&mut *tx)
            .await?;

        let mevcut_fatura: Option<i32> = sqlx::query_scalar(
            "SELECT fatura_id FROM fatura WHERE rezervasyon_id = ? FOR UPDATE",
        )
        .bind(rez_id)
        .fetch_optional(&mut *tx)
        .await?;

        if mevcut_fatura.is_none() {
            let hazir = HazirFatura::varsayilanlarla_doldur(
                fatura_req.fatura_basligi.as_deref(),
                fatura_req.vergi_no.as_deref(),
                fatura_req.fatura_adresi.as_deref(),
                fatura_req.odeme_yontemi.as_deref(),
                &musteri_ad_soyad,
                &musteri_tc,
            )?;

            sqlx::query(
                r#"
                INSERT INTO fatura(
                    rezervasyon_id,
                    fatura_basligi,
                    vergi_no,
                    fatura_adresi,
                    toplam_tutar,
                    odeme_yontemi
                )
                VALUES(?, ?, ?, ?, ?, ?)
                "#,
            )
            .bind(rez_id)
            .bind(&hazir.fatura_basligi)
            .bind(&hazir.vergi_no)
            .bind(&hazir.fatura_adresi)
            .bind(toplam_ucret.unwrap_or(Decimal::ZERO))
            .bind(hazir.odeme_yontemi.as_str())
            .execute(&mut *tx)
            .await?;
        }

        sqlx::query("UPDATE rezervasyon SET durum = ?, odendi_mi = TRUE WHERE rezervasyon_id = ?")
            .bind(RezervasyonDurum::Tamamlandi.as_str())
            .bind(rez_id)
            .execute(&mut *tx)
            .await?;

        sqlx::query("UPDATE odalar SET oda_durum = ? WHERE oda_id = ?")
            .bind(OdaDurum::Temizlenecek.as_str())
            .bind(oda_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn rezervasyon_iptal_id_ile(
        pool: &MySqlPool,
        rez_id: i32,
    ) -> Result<(), AppError> {
        let mut tx = pool.begin().await?;

        let kayit = sqlx::query_as::<_, (i32, String)>(
            r#"
            SELECT oda_id, COALESCE(durum, 'Onaylandi')
            FROM rezervasyon
            WHERE rezervasyon_id = ?
            FOR UPDATE
            "#,
        )
        .bind(rez_id)
        .fetch_optional(&mut *tx)
        .await?;

        let Some((oda_id, durum_str)) = kayit else {
            return Err(AppError::NotFound("Rezervasyon bulunamadı.".to_string()));
        };

        let durum = RezervasyonDurum::parse(&durum_str)?;
        if !durum.iptal_edilebilir_mi() {
            return Err(AppError::BadRequest(
                "İptal işlemi yapılamadı (rezervasyon zaten tamamlandı veya iptal edildi)."
                    .to_string(),
            ));
        }

        sqlx::query("SELECT oda_id FROM odalar WHERE oda_id = ? FOR UPDATE")
            .bind(oda_id)
            .fetch_optional(&mut *tx)
            .await?;

        sqlx::query("UPDATE rezervasyon SET durum = ? WHERE rezervasyon_id = ?")
            .bind(RezervasyonDurum::Iptal.as_str())
            .bind(rez_id)
            .execute(&mut *tx)
            .await?;

        sqlx::query(
            r#"
            UPDATE odalar
            SET oda_durum = ?
            WHERE oda_id = ?
              AND oda_durum = 'Dolu'
              AND NOT EXISTS (
                  SELECT 1 FROM rezervasyon
                  WHERE oda_id = ? AND durum = 'Aktif'
              )
            "#,
        )
        .bind(OdaDurum::Musait.as_str())
        .bind(oda_id)
        .bind(oda_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn rezervasyon_misafirlerini_getir(
        pool: &MySqlPool,
        rez_id: i32,
    ) -> Result<RezervasyonMisafirOzeti, AppError> {
        let rez_oda = sqlx::query_as::<_, (String, i32)>(
            r#"
            SELECT o.oda_no, o.oda_kapasite
            FROM rezervasyon r
            JOIN odalar o ON r.oda_id = o.oda_id
            WHERE r.rezervasyon_id = ?
            "#,
        )
        .bind(rez_id)
        .fetch_optional(pool)
        .await?;

        let Some((oda_no, oda_kapasite)) = rez_oda else {
            return Err(AppError::NotFound("Rezervasyon bulunamadı.".to_string()));
        };

        let misafirler = sqlx::query_as::<_, Musteri>(
            r#"
            SELECT m.musteri_id, m.ad, m.soyad, m.tc_kimlik, m.telefon, m.dogum_tarihi, m.e_mail
            FROM rezervasyon_misafir rm
            JOIN musteri m ON rm.musteri_id = m.musteri_id
            WHERE rm.rezervasyon_id = ?
            ORDER BY m.musteri_id ASC
            "#,
        )
        .bind(rez_id)
        .fetch_all(pool)
        .await?;

        let mevcut_kisi_sayisi = 1 + misafirler.len();

        Ok(RezervasyonMisafirOzeti {
            rezervasyon_id: rez_id,
            oda_no,
            oda_kapasite,
            mevcut_kisi_sayisi,
            misafirler,
        })
    }

    pub async fn rezervasyon_misafir_ekle_guvenli(
        pool: &MySqlPool,
        rez_id: i32,
        musteri_id: i32,
    ) -> Result<(), AppError> {
        let mut tx = pool.begin().await?;

        let rez = sqlx::query_as::<_, (i32, i32, String, i32)>(
            r#"
            SELECT r.musteri_id, r.oda_id, COALESCE(r.durum, 'Onaylandi'), o.oda_kapasite
            FROM rezervasyon r
            JOIN odalar o ON r.oda_id = o.oda_id
            WHERE r.rezervasyon_id = ?
            FOR UPDATE
            "#,
        )
        .bind(rez_id)
        .fetch_optional(&mut *tx)
        .await?;

        let Some((sahip_id, _oda_id, durum_str, oda_kapasite)) = rez else {
            return Err(AppError::NotFound("Rezervasyon bulunamadı.".to_string()));
        };

        let durum = RezervasyonDurum::parse(&durum_str)?;
        if !durum.misafir_eklenebilir_mi() {
            return Err(AppError::BadRequest(
                "Yalnızca onaylı veya aktif rezervasyonlara ek misafir eklenebilir.".to_string(),
            ));
        }

        if musteri_id == sahip_id {
            return Err(AppError::BadRequest(
                "Rezervasyon sahibi kendi rezervasyonuna ek misafir olarak eklenemez.".to_string(),
            ));
        }

        let misafir_var: Option<i32> =
            sqlx::query_scalar("SELECT musteri_id FROM musteri WHERE musteri_id = ?")
                .bind(musteri_id)
                .fetch_optional(&mut *tx)
                .await?;

        if misafir_var.is_none() {
            return Err(AppError::NotFound(
                "Eklenecek müşteri bulunamadı.".to_string(),
            ));
        }

        let zaten_ekli: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*)
            FROM rezervasyon_misafir
            WHERE rezervasyon_id = ? AND musteri_id = ?
            FOR UPDATE
            "#,
        )
        .bind(rez_id)
        .bind(musteri_id)
        .fetch_one(&mut *tx)
        .await?;

        if zaten_ekli > 0 {
            return Err(AppError::Conflict(
                "Bu kişi zaten bu rezervasyona ekli.".to_string(),
            ));
        }

        let mevcut_misafir: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM rezervasyon_misafir WHERE rezervasyon_id = ? FOR UPDATE",
        )
        .bind(rez_id)
        .fetch_one(&mut *tx)
        .await?;

        if !kapasite_yeterli_mi(oda_kapasite, mevcut_misafir as usize, 1) {
            return Err(AppError::Conflict(
                "Oda kapasitesi dolu, yeni misafir eklenemez.".to_string(),
            ));
        }

        sqlx::query("INSERT INTO rezervasyon_misafir(rezervasyon_id, musteri_id) VALUES(?, ?)")
            .bind(rez_id)
            .bind(musteri_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn fatura_kes_guvenli(
        pool: &MySqlPool,
        req: &FaturaKesRequest,
    ) -> Result<i32, AppError> {
        let mut tx = pool.begin().await?;

        let kayit = sqlx::query_as::<_, (String, Option<Decimal>, String, String)>(
            r#"
            SELECT
                COALESCE(r.durum, 'Onaylandi'),
                r.toplam_ucret,
                CONCAT(m.ad, ' ', m.soyad),
                m.tc_kimlik
            FROM rezervasyon r
            JOIN musteri m ON r.musteri_id = m.musteri_id
            WHERE r.rezervasyon_id = ?
            FOR UPDATE
            "#,
        )
        .bind(req.rezervasyon_id)
        .fetch_optional(&mut *tx)
        .await?;

        let Some((durum_str, rez_toplam_ucret, musteri_ad_soyad, musteri_tc)) = kayit else {
            return Err(AppError::NotFound("Rezervasyon bulunamadı.".to_string()));
        };

        if RezervasyonDurum::parse(&durum_str)? == RezervasyonDurum::Iptal {
            return Err(AppError::BadRequest(
                "İptal edilmiş rezervasyon için fatura kesilemez.".to_string(),
            ));
        }

        let mevcut_fatura: Option<i32> = sqlx::query_scalar(
            "SELECT fatura_id FROM fatura WHERE rezervasyon_id = ? FOR UPDATE",
        )
        .bind(req.rezervasyon_id)
        .fetch_optional(&mut *tx)
        .await?;

        if mevcut_fatura.is_some() {
            return Err(AppError::Conflict(
                "Bu rezervasyon için zaten bir fatura kesilmiş.".to_string(),
            ));
        }

        let hazir = HazirFatura::varsayilanlarla_doldur(
            req.fatura_basligi.as_deref(),
            req.vergi_no.as_deref(),
            req.fatura_adresi.as_deref(),
            req.odeme_yontemi.as_deref(),
            &musteri_ad_soyad,
            &musteri_tc,
        )?;

        let toplam_tutar = req
            .toplam_tutar
            .or(rez_toplam_ucret)
            .unwrap_or(Decimal::ZERO);

        if toplam_tutar <= Decimal::ZERO {
            return Err(AppError::BadRequest(
                "Fatura tutarı 0'dan büyük olmalıdır.".to_string(),
            ));
        }

        let res = sqlx::query(
            r#"
            INSERT INTO fatura(
                rezervasyon_id,
                fatura_basligi,
                vergi_no,
                fatura_adresi,
                toplam_tutar,
                odeme_yontemi
            )
            VALUES(?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(req.rezervasyon_id)
        .bind(&hazir.fatura_basligi)
        .bind(&hazir.vergi_no)
        .bind(&hazir.fatura_adresi)
        .bind(toplam_tutar)
        .bind(hazir.odeme_yontemi.as_str())
        .execute(&mut *tx)
        .await?;

        sqlx::query("UPDATE rezervasyon SET odendi_mi = TRUE WHERE rezervasyon_id = ?")
            .bind(req.rezervasyon_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(res.last_insert_id() as i32)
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

    pub async fn tum_faturalari_getir(
        pool: &MySqlPool,
        telefon: Option<&str>,
    ) -> Result<Vec<FaturaDetay>, sqlx::Error> {
        match telefon.map(str::trim).filter(|s| !s.is_empty()) {
            Some(tel) => {
                let pattern = format!("%{}%", tel);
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
                    WHERE m.telefon LIKE ?
                    ORDER BY f.fatura_id DESC
                "#;

                sqlx::query_as::<_, FaturaDetay>(sql)
                    .bind(&pattern)
                    .fetch_all(pool)
                    .await
            }
            None => {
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
        }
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
