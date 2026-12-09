use crate::{
    dto::google::{BusyRange, GoogleAccount, ListEvents, RefreshTokenResponse},
    error::ApiError,
    services::crypto,
    state::AppState,
};

pub async fn get_access_token(state: &AppState) -> Result<String, ApiError> {
    let account: GoogleAccount = sqlx::query_as("SELECT * FROM google_accounts limit 1")
        .fetch_one(&state.db)
        .await?;
    if let (Some(access_token), Some(expires_at)) =
        (&account.access_token, account.access_token_expires_at)
    {
        if expires_at > chrono::Utc::now() + chrono::TimeDelta::seconds(60) {
            return Ok(access_token.clone());
        }
    }
    let refresh_token = crypto::decrypt_token(&state.google_token_key, &account.refresh_token)?;
    let resp: RefreshTokenResponse = state
        .http_client
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("client_id", state.google_client_id.as_str()),
            ("client_secret", state.google_client_secret.as_str()),
            ("refresh_token", refresh_token.as_str()),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await
        .map_err(|e| ApiError::BadRequest(format!("Token refresh failed: {e}")))?
        .json()
        .await
        .map_err(|e| ApiError::BadRequest(format!("Invalid refresh response: {e}")))?;

    let expires_at = chrono::Utc::now() + chrono::TimeDelta::seconds(resp.expires_in);
    sqlx::query(
        "UPDATE google_accounts SET access_token = ?, access_token_expires_at = ? WHERE id = ?",
    )
    .bind(&resp.access_token)
    .bind(expires_at)
    .bind(account.id)
    .execute(&state.db)
    .await?;
    Ok(resp.access_token)
}

pub async fn list_busy_ranges(
    state: &AppState,
    calendar_id: &str,
) -> Result<Vec<BusyRange>, ApiError> {
    let access_token = get_access_token(state).await?;
    let mut url = reqwest::Url::parse("https://www.googleapis.com/calendar/v3/calendars").unwrap();
    url.path_segments_mut()
        .unwrap()
        .push(calendar_id)
        .push("events");
    let resp: ListEvents = state
        .http_client
        .get(url)
        .query(&[("singleEvents", "true")])
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|e| ApiError::BadRequest(format!("Failed to list calendar events: {e}")))?
        .json()
        .await
        .map_err(|e| ApiError::BadRequest(format!("Invalid event response: {e}")))?;

    Ok(resp
        .items
        .into_iter()
        .filter(|e| e.status != "cancelled")
        .filter_map(|e| {
            Some(BusyRange {
                start: e.start.as_date()?,
                end: e.end.as_date()?,
            })
        })
        .collect())
}

pub async fn sync_calendar_events(
    state: &AppState,
    apartment_id: i64,
    calendar_id: &str,
) -> Result<Vec<BusyRange>, ApiError> {
    let ranges = list_busy_ranges(state, calendar_id).await?;
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "DELETE FROM external_calendar_events WHERE apartment_id = ? AND source = 'google'",
    )
    .bind(apartment_id)
    .execute(&mut *tx)
    .await?;
    for range in &ranges {
        sqlx::query(
            "INSERT INTO external_calendar_events (apartment_id, start_date, end_date, source) VALUES (?, ?, ?, 'google')",
        )
        .bind(apartment_id)
        .bind(range.start)
        .bind(range.end)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    Ok(ranges)
}
