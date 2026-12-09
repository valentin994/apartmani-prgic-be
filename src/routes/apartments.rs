use crate::{
    handlers::apartments::{apartment_availability, list_apartments, update_apartment},
    state::AppState,
};

use axum::{
    Router,
    routing::{get, patch},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/{id}", patch(update_apartment))
        .route("/", get(list_apartments))
        .route("/availability/{apartment_id}", get(apartment_availability))
}
