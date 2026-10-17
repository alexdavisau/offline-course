-- Each customer, as the old table and the current list see them.
SELECT v.customer_id, v.name
FROM customers_v1 v
JOIN customers c ON c.customer_id = v.customer_id
WHERE v.status = 'active'
  AND c.status = 'active';
