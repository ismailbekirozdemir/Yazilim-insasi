mod db;
mod error;
mod handlers;
mod middleware;
mod models;
mod routes;
mod state;

use crate::db::Db;
use crate::state::AppState;
use std::env;
use std::time::Duration;

// Gecikmiş çıkışların otomatik kapatılması için kontrol aralığı (saniye cinsinden, 1 saat).
const GECIKMIS_CIKIS_ARALIGI_SN: u64 = 3600;

// Ctrl+C sinyali geldiğinde devam eden isteklerin güvenli şekilde tamamlanmasını sağlar.
async fn shutdown_signal() {
    if let Err(err) = tokio::signal::ctrl_c().await {
        eprintln!("Kapatma sinyali dinlenemedi: {}", err);
        return;
    }
    println!("Kapatma sinyali alındı, devam eden istekler tamamlanıyor...");
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    dotenvy::from_filename("../.env").ok();

    let db = match Db::new().await {
        Ok(db) => db,
        Err(err) => {
            eprintln!("Veritabanına bağlanılamadı: {}", err);
            eprintln!("Lütfen .env içindeki DATABASE_URL ayarını ve MySQL sunucusunu kontrol edin.");
            std::process::exit(1);
        }
    };

    match Db::gecikmis_cikislari_kapat(&db.pool).await {
        Ok(sayi) => println!("Açılış kontrolü: {} gecikmiş çıkış kapatıldı.", sayi),
        Err(err) => eprintln!("Açılış gecikmiş çıkış kontrolü başarısız: {}", err),
    }

    let zamanlayici_pool = db.pool.clone();
    let zamanlayici = tokio::spawn(async move {
        let mut aralik = tokio::time::interval(Duration::from_secs(GECIKMIS_CIKIS_ARALIGI_SN));
        aralik.tick().await;
        loop {
            aralik.tick().await;
            match Db::gecikmis_cikislari_kapat(&zamanlayici_pool).await {
                Ok(sayi) if sayi > 0 => {
                    println!("Zamanlayıcı: {} gecikmiş çıkış kapatıldı.", sayi);
                }
                Ok(_) => {}
                Err(err) => eprintln!("Zamanlayıcı gecikmiş çıkış hatası: {}", err),
            }
        }
    });

    let state = AppState::new(db.pool);
    let app = routes::build_router(state);

    let addr = env::var("SERVER_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("Sunucu adresi dinlenemedi ({}): {}", addr, err);
            std::process::exit(1);
        }
    };

    println!("Otel Yönetim Paneli çalışıyor: http://{}", addr);
    let sunucu_sonucu = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await;

    zamanlayici.abort();

    if let Err(err) = sunucu_sonucu {
        eprintln!("Sunucu hatası: {}", err);
        std::process::exit(1);
    }
}
