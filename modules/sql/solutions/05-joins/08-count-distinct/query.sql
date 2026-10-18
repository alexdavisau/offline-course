SELECT COUNT(*) AS rows_returned, COUNT(DISTINCT c.customer_id) AS customers
FROM customers AS c
JOIN addresses AS a ON a.customer_id = c.customer_id;
