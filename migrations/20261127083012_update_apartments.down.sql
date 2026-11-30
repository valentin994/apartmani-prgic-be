-- Add down migration script here
ALTER TABLE apartments DROP COLUMN beds;
ALTER TABLE apartments DROP COLUMN capacity;
ALTER TABLE apartments DROP COLUMN bedrooms;

ALTER TABLE reservations DROP COLUMN guests;
