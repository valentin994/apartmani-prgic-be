use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Apartment {
    pub id: i64,
    pub price: u16,
    pub beds: u8,
    pub bedrooms: u8,
    pub capacity: u8,
}

#[derive(Debug, Deserialize)]
pub struct UpdateApartment {
    pub price: u16,
}
