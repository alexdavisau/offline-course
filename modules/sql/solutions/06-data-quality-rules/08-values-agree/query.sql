SELECT c.name, c.suburb, a.suburb
FROM customers AS c
JOIN addresses AS a ON a.customer_id = c.customer_id
WHERE a.kind = 'home' AND c.suburb <> a.suburb;
