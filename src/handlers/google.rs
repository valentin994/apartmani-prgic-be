use crate::{
    auth::RequireAdmin,
    dto::google::{
        BusyRange, CalendarListEntry, GoogleCallbackQuery, ListGoogleCalendar, TokenResponse,
        decode_email_from_id_token,
    },
    error::ApiError,
    services::{
        crypto::{self},
        google_calendars::{self},
    },
    state::AppState,
};
use axum::{
    Json,
    extract::{Path, Query, State},
    response::Redirect,
};
use chrono::TimeDelta;

pub async fn authorize_google(
    _require_admin: RequireAdmin,
    State(state): State<AppState>,
) -> Redirect {
    let url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth\
         ?client_id={}&redirect_uri={}&response_type=code\
         &scope=https://www.googleapis.com/auth/calendar%20openid%20email\
         &access_type=offline&prompt=consent",
        state.google_client_id, state.google_redirect_uri,
    );
    Redirect::to(&url)
}

pub async fn google_callback(
    State(state): State<AppState>,
    Query(params): Query<GoogleCallbackQuery>,
) -> Result<&'static str, ApiError> {
    let token_response: TokenResponse = state
        .http_client
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", params.code.as_str()),
            ("client_id", state.google_client_id.as_str()),
            ("client_secret", state.google_client_secret.as_str()),
            ("redirect_uri", state.google_redirect_uri.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| ApiError::BadRequest(format!("Google authorization failed: {e}")))?
        .json()
        .await
        .map_err(|e| ApiError::BadRequest(format!("invalid token response {e}")))?;

    let refresh_token = token_response
        .refresh_token
        .ok_or_else(|| ApiError::BadRequest("Google did not return a refresh token".into()))?;

    let encrypted = crypto::encrypt_token(&state.google_token_key, &refresh_token);
    let expired_at = chrono::Utc::now() + TimeDelta::seconds(token_response.expires_in);
    sqlx::query(
        r#"
        INSERT INTO google_accounts (email, refresh_token, access_token, access_token_expires_at)
        VALUES (?, ?, ?, ?)
        ON CONFLICT(email) DO UPDATE SET
            refresh_token = excluded.refresh_token,
            access_token = excluded.access_token,
            access_token_expires_at = excluded.access_token_expires_at
        "#,
    )
    .bind(decode_email_from_id_token(&token_response.id_token)?)
    .bind(encrypted)
    .bind(token_response.access_token)
    .bind(expired_at)
    .execute(&state.db)
    .await?;

    Ok("Google calendar connected")
}

pub async fn list_google_calendars(
    _require_admin: RequireAdmin,
    State(state): State<AppState>,
) -> Result<Json<Vec<CalendarListEntry>>, ApiError> {
    let access_token = google_calendars::get_access_token(&state).await?;
    let resp: ListGoogleCalendar = state
        .http_client
        .get("https://www.googleapis.com/calendar/v3/users/me/calendarList")
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|e| ApiError::BadRequest(format!("Failed to list calendars: {e}")))?
        .json()
        .await
        .map_err(|e| ApiError::BadRequest(format!("Invalid calendar response: {e}")))?;
    Ok(Json(resp.items))
}

pub async fn get_calendar(
    Path(apartment_id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Vec<BusyRange>>, ApiError> {
    tracing::info!(
        "Trying to find the available dates for apartment {:?}",
        apartment_id
    );
    let calendar_id: Option<String> =
        sqlx::query_scalar("SELECT calendar_id from apartments where id = ?")
            .bind(apartment_id)
            .fetch_optional(&state.db)
            .await?
            .flatten();
    let calendar_id = calendar_id.ok_or(ApiError::NotFound)?;
    let ranges = google_calendars::list_busy_ranges(&state, &calendar_id).await?;
    Ok(Json(ranges))
}
