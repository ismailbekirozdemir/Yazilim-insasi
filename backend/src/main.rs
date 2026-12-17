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
    if let Err(err) = axum::serve(listener, app).await {
        eprintln!("Sunucu hatası: {}", err);
        std::process::exit(1);
    }
}
