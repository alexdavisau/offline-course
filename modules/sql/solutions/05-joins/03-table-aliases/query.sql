SELECT c.name, a.kind
FROM customers AS c
JOIN addresses AS a ON a.customer_id = c.customer_id
WHERE a.suburb = 'Glebe';
