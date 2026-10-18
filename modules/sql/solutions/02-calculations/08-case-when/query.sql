SELECT order_id, CASE WHEN quantity >= 3 THEN 'big' ELSE 'small' END AS size
FROM orders
WHERE paid_by = 'cash';
