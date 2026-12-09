use crate::handlers::google::{
    authorize_google, get_calendar, google_callback, list_google_calendars,
};
use axum::{Router, routing::get};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/authorize", get(authorize_google))
        .route("/callback", get(google_callback))
        .route("/calendar", get(list_google_calendars))
        .route("/busy-dates/{apartment_id}", get(get_calendar))
}
