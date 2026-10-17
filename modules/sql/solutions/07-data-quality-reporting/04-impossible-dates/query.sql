SELECT a.address_id, a.updated_at
FROM addresses AS a
JOIN customers AS c ON c.customer_id = a.customer_id
WHERE a.updated_at > '2026-03-16' OR a.updated_at < c.joined;
