-- Add up migration script here
create table external_calendar_events(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    apartment_id integer not null references apartments(id),
    start_date date not null,
    end_date date not null,
    source text not null
);
