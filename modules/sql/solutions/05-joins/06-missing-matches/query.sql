SELECT c.customer_id, c.name
FROM customers AS c
LEFT JOIN addresses AS a ON a.customer_id = c.customer_id
WHERE a.address_id IS NULL;
