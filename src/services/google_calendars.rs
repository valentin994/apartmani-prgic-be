use crate::{
    dto::google::{GoogleAccount, RefreshTokenResponse},
    error::ApiError,
    services::crypto,
    state::AppState,
};

pub async fn get_access_token(state: &AppState) -> Result<String, ApiError> {
    let account: GoogleAccount = sqlx::query_as("SELECT * FROM google_accounts limit 1")
        .fetch_one(&state.db)
        .await?;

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

    Ok(resp.access_token)
}
