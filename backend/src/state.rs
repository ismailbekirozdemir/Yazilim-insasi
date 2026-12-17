use chrono::{DateTime, Duration, Utc};
use sqlx::mysql::MySqlPool;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AdminSession {
    pub admin_id: i32,
    pub kullanici_adi: String,
    pub ad_soyad: Option<String>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub sessions: Arc<RwLock<HashMap<String, AdminSession>>>,
}

impl AppState {
    pub fn new(pool: MySqlPool) -> Self {
        Self {
            pool,
            sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn create_session(
        &self,
        admin_id: i32,
        kullanici_adi: String,
        ad_soyad: Option<String>,
    ) -> String {
        let token = Uuid::new_v4().to_string();
        let session = AdminSession {
            admin_id,
            kullanici_adi,
            ad_soyad,
            expires_at: Utc::now() + Duration::hours(24),
        };

        let mut guard = self.sessions.write().await;
        guard.insert(token.clone(), session);
        token
    }

    pub async fn get_session(&self, token: &str) -> Option<AdminSession> {
        let now = Utc::now();
        let session = {
            let guard = self.sessions.read().await;
            guard.get(token).cloned()
        };

        match session {
            Some(s) if s.expires_at > now => Some(s),
            Some(_) => {
                let mut guard = self.sessions.write().await;
                guard.remove(token);
                None
            }
            None => None,
        }
    }

    pub async fn remove_session(&self, token: &str) {
        let mut guard = self.sessions.write().await;
        guard.remove(token);
    }
}
