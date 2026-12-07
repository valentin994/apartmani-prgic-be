use base64::Engine;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

use crate::error::ApiError;

#[derive(Debug, FromRow)]
pub struct GoogleAccount {
    pub id: i64,
    pub email: String,
    pub refresh_token: Vec<u8>,
    pub access_token: Option<String>,
    pub access_token_expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct GoogleCallbackQuery {
    pub code: String,
}

#[derive(Debug, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in: i64,
    pub id_token: String,
}

#[derive(Debug, Deserialize)]
pub struct RefreshTokenResponse {
    pub access_token: String,
    pub expires_in: i64,
}

#[derive(Debug, Deserialize)]
pub struct IdTokenClaims {
    email: String,
}

pub fn decode_email_from_id_token(id_token: &str) -> Result<String, ApiError> {
    let payload_b64 = id_token
        .split('.')
        .nth(1)
        .ok_or_else(|| ApiError::BadRequest("Malformed id_token".to_string()))?;
    let payload_bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|e| ApiError::BadRequest(format!("Invalid id_token encoding: {e}")))?;
    let claims: IdTokenClaims = serde_json::from_slice(&payload_bytes)
        .map_err(|e| ApiError::BadRequest(format!("Invalid id_token claims: {e}")))?;
    Ok(claims.email)
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CalendarListEntry {
    pub id: String,
    pub summary: String,
}
#[derive(Debug, Deserialize)]
pub struct ListGoogleCalendar {
    pub kind: String,
    pub items: Vec<CalendarListEntry>,
}
