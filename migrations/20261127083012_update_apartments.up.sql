-- Add up migration script here
ALTER TABLE apartments
ADD COLUMN beds INTEGER NOT NULL DEFAULT 1;

ALTER TABLE apartments
ADD COLUMN capacity INTEGER NOT NULL DEFAULT 1;

ALTER TABLE apartments
ADD COLUMN bedrooms INTEGER NOT NULL DEFAULT 1;

UPDATE apartments
SET beds = 1, capacity = 4, bedrooms = 1
WHERE id = 1;


UPDATE apartments
SET beds = 3, capacity = 6, bedrooms = 3
WHERE id = 2;


UPDATE apartments
SET beds = 1, capacity = 2, bedrooms = 1
WHERE id = 3;

ALTER TABLE reservations
ADD COLUMN guests INTEGER NOT NULL DEFAULT 1;
