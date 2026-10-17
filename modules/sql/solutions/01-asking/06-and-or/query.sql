SELECT order_id, quantity
FROM orders
WHERE paid_by = 'cash' AND quantity >= 2;
