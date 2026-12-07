-- Add down migration script here
ALTER TABLE apartments
DROP COLUMN google_account_id;

DROP TABLE google_accounts;
