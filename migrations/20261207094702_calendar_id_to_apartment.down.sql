-- Add down migration script here
ALTER TABLE apartments
DROP COLUMN calendar_id;
