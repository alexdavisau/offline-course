SELECT order_id, date(ordered_at) AS day
FROM orders
WHERE paid_by = 'cash' AND quantity >= 3;
