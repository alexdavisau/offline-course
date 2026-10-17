SELECT a.address_id, a.customer_id
FROM addresses AS a
LEFT JOIN customers AS c ON c.customer_id = a.customer_id
WHERE c.customer_id IS NULL;
