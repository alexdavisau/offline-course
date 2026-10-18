SELECT 100.0 * SUM(email IS NULL) / COUNT(*) AS missing_pct
FROM customers;
