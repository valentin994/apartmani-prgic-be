-- Add up migration script here
ALTER TABLE apartments
ADD COLUMN calendar_id TEXT;
