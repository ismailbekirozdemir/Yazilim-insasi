pub mod admin_repo;
pub mod musteri_repo;
pub mod oda_repo;
pub mod rapor_repo;
pub mod rez_repo;

use sqlx::mysql::{MySqlPool, MySqlPoolOptions};
use std::env;

pub struct Db{
    pub pool: MySqlPool,
}

impl Db{
    pub async fn new() -> Result<Self, sqlx::Error> {
        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "mysql://root:@127.0.0.1:3306/otel".to_string());

        let pool = MySqlPoolOptions::new()
            .max_connections(10)
            .connect(&database_url)
            .await?;

        let db = Self { pool };
        db.veritabani_olustur().await?;

        Ok(db)
    }

    pub async fn veritabani_olustur(&self) -> Result<(), sqlx::Error> {
        let tablolar = [
            r#"
            CREATE TABLE IF NOT EXISTS odalar(
                oda_id INT AUTO_INCREMENT PRIMARY KEY,
                oda_no VARCHAR(20) NOT NULL UNIQUE,
                oda_kapasite INT NOT NULL,
                oda_durum VARCHAR(30) DEFAULT 'Müsait'
            ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
            "#,
            r#"
            CREATE TABLE IF NOT EXISTS musteri(
                musteri_id INT AUTO_INCREMENT PRIMARY KEY,
                ad VARCHAR(20) NOT NULL,
                soyad VARCHAR(20) NOT NULL,
                tc_kimlik CHAR(11) NOT NULL UNIQUE,
                telefon VARCHAR(20) NOT NULL UNIQUE,
                dogum_tarihi DATE NOT NULL,
                e_mail VARCHAR(50) UNIQUE
            )ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
            "#,
            r#"
            CREATE TABLE IF NOT EXISTS rezervasyon( 
                rezervasyon_id INT AUTO_INCREMENT PRIMARY KEY,
                musteri_id INT NOT NULL,
                oda_id INT NOT NULL,
                islem_tarihi DATETIME DEFAULT CURRENT_TIMESTAMP,
                giris_tarihi DATE NOT NULL,
                cikis_tarihi DATE NOT NULL,
                toplam_ucret DECIMAL(10, 2),
                odendi_mi BOOLEAN DEFAULT FALSE,
                durum VARCHAR(20) DEFAULT 'Onaylandi',
                FOREIGN KEY (musteri_id)
                    REFERENCES musteri (musteri_id) ON DELETE RESTRICT,
                FOREIGN KEY (oda_id)
                    REFERENCES odalar (oda_id) ON DELETE RESTRICT
            )ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
            "#,
            r#"
            CREATE TABLE IF NOT EXISTS rezervasyon_misafir(
                rezervasyon_id INT NOT NULL,
                musteri_id INT NOT NULL,
                PRIMARY KEY(rezervasyon_id, musteri_id),
                FOREIGN KEY (rezervasyon_id) 
                    REFERENCES rezervasyon (rezervasyon_id) ON DELETE CASCADE,
                FOREIGN KEY (musteri_id) 
                    REFERENCES musteri (musteri_id) ON DELETE RESTRICT 
            )ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
            "#,
            r#"
            CREATE TABLE IF NOT EXISTS fatura(
                fatura_id INT PRIMARY KEY AUTO_INCREMENT,
                rezervasyon_id INT NOT NULL UNIQUE,
                fatura_basligi VARCHAR(50) NOT NULL,
                vergi_no VARCHAR(30),
                fatura_adresi VARCHAR(70),
                toplam_tutar DECIMAL(10, 2),
                fatura_tarihi DATETIME DEFAULT CURRENT_TIMESTAMP,
                odeme_yontemi VARCHAR(20) DEFAULT 'Nakit',
                FOREIGN KEY (rezervasyon_id) 
                    REFERENCES rezervasyon (rezervasyon_id) ON DELETE RESTRICT
            )ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
            "#,
            r#"
            CREATE TABLE IF NOT EXISTS adminler(
                admin_id INT AUTO_INCREMENT PRIMARY KEY,
                kullanici_adi VARCHAR(50) NOT NULL UNIQUE,
                sifre_hash VARCHAR(255) NOT NULL,
                ad_soyad VARCHAR(100),
                olusturma_tarihi DATETIME DEFAULT CURRENT_TIMESTAMP
            )ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
            "#
        ];

        for sql in tablolar {
            sqlx::query(sql).execute(&self.pool).await?;
        }

        sqlx::query("ALTER TABLE fatura MODIFY COLUMN odeme_yontemi VARCHAR(20) DEFAULT 'Nakit'")
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}
