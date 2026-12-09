use crate::{services::google_calendars, state::AppState};

pub async fn run_calendar_sync(state: AppState) {
    let mut interval = tokio::time::interval(std::time::Duration::from_mins(1));
    loop {
        interval.tick().await;
        let apartments: Vec<(i64, String)> =
            sqlx::query_as("SELECT id, calendar_id from apartments where calendar_id is not null")
                .fetch_all(&state.db)
                .await
                .unwrap_or_default();
        for (apartment_id, calendar_id) in apartments {
            if let Err(e) =
                google_calendars::sync_calendar_events(&state, apartment_id, &calendar_id).await
            {
                tracing::error!("Calendar sync failed: {:?}", e)
            };
        }
    }
}
