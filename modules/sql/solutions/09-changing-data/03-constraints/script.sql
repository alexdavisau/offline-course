CREATE TABLE staff (
  staff_id    INTEGER PRIMARY KEY,
  name        TEXT NOT NULL,
  email       TEXT UNIQUE,
  hourly_rate REAL CHECK (hourly_rate > 0)
);
SELECT name, type FROM pragma_table_info('staff');
