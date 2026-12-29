use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use sqlx::error::ErrorKind;
use sqlx::mysql::MySqlDatabaseError;

#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Unauthorized(String),
    NotFound(String),
    Conflict(String),
    Internal(String),
}

impl AppError {
    fn from_mysql_error_number(number: u16) -> Option<Self> {
        match number {
            1062 => Some(AppError::Conflict(
                "Bu kayıt zaten mevcut (benzersiz alan çakışması).".to_string(),
            )),
            1451 | 1452 => Some(AppError::BadRequest(
                "İlişkili kayıt bulunamadı veya silinemez.".to_string(),
            )),
            _ => None,
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg),
            AppError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        if let sqlx::Error::Database(db_err) = &err {
            if let Some(mysql_err) = db_err.try_downcast_ref::<MySqlDatabaseError>() {
                if let Some(mapped) = Self::from_mysql_error_number(mysql_err.number()) {
                    return mapped;
                }
            }

            match db_err.kind() {
                ErrorKind::UniqueViolation => {
                    return AppError::Conflict(
                        "Bu kayıt zaten mevcut (benzersiz alan çakışması).".to_string(),
                    );
                }
                ErrorKind::ForeignKeyViolation => {
                    return AppError::BadRequest(
                        "İlişkili kayıt bulunamadı veya silinemez.".to_string(),
                    );
                }
                _ => {}
            }
        }
        AppError::Internal(format!("Veritabanı hatası: {}", err))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mysql_hata_numaralari_uygun_http_durumuna_donusur() {
        assert!(matches!(
            AppError::from_mysql_error_number(1062),
            Some(AppError::Conflict(_))
        ));
        assert!(matches!(
            AppError::from_mysql_error_number(1451),
            Some(AppError::BadRequest(_))
        ));
        assert!(matches!(
            AppError::from_mysql_error_number(1452),
            Some(AppError::BadRequest(_))
        ));
        assert!(AppError::from_mysql_error_number(1045).is_none());
    }
}
