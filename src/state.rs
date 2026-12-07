use reqwest::Client;
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

use base64::engine::{Engine, general_purpose::STANDARD};

use resend_rs::Resend;

use crate::error::ApiError;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub resend_client: Resend,
    pub google_token_key: [u8; 32],
    pub google_client_id: String,
    pub google_client_secret: String,
    pub google_redirect_uri: String,
    pub http_client: Client,
}

impl AppState {
    pub async fn new(database_url: &str) -> Result<Self, ApiError> {
        let options = SqliteConnectOptions::new()
            .filename(database_url)
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal);

        let db = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await?;

        let resend_api_key = std::env::var("RESEND_API_KEY").expect("Resend api key is not set");
        let resend_client = Resend::new(&resend_api_key);

        let key_b64 = std::env::var("GOOGLE_TOKEN_ENCRYPTION_KEY")
            .expect("GOOGLE_TOKEN_ENCRYPTION_KEY is not set");
        let key_bytes = STANDARD
            .decode(&key_b64)
            .expect("GOOGLE_TOKEN_ENCRYPTION_KEY is not valid base64");
        let google_token_key: [u8; 32] = key_bytes
            .try_into()
            .expect("GOOGLE_TOKEN_ENCRYPTION_KEY must decode to exactly 32 bytes");
        let google_client_id =
            std::env::var("GOOGLE_CLIENT_ID").expect("GOOGLE_CLIENT_ID is not set");
        let google_client_secret =
            std::env::var("GOOGLE_CLIENT_SECRET").expect("GOOGLE_CLIENT_SECRET is not set");
        let google_redirect_uri =
            std::env::var("GOOGLE_REDIRECT_URI").expect("GOOGLE_REDIRECT_URI is not set");

        let http_client = reqwest::Client::new();

        Ok(Self {
            db,
            resend_client,
            google_token_key,
            google_client_id,
            google_client_secret,
            google_redirect_uri,
            http_client,
        })
    }
}
