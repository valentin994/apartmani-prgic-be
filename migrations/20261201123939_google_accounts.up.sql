-- Add up migration script here
CREATE TABLE google_accounts(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    email TEXT NOT NULL UNIQUE,
    refresh_token TEXT NOT NULL,
    access_token TEXT,
    access_token_expires_at DATETIME,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

ALTER TABLE apartments
ADD COLUMN google_account_id INTEGER
REFERENCES google_accounts(id);
