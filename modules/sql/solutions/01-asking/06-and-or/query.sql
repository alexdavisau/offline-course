SELECT order_id, item_id
FROM orders
WHERE (item_id = 1 OR item_id = 4) AND paid_by = 'cash';
