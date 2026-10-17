SELECT julianday('2026-03-16') - julianday(MAX(joined)) AS days_old
FROM customers;
