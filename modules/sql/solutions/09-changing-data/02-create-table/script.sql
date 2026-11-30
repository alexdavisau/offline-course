CREATE TABLE suppliers (
  supplier_id  INTEGER PRIMARY KEY,
  name         TEXT,
  phone        TEXT,
  delivery_fee REAL
);
SELECT name, type FROM pragma_table_info('suppliers');
