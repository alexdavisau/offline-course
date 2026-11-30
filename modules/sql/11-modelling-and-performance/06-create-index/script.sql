-- Write your CREATE INDEX first.


-- The question the index is for:
SELECT order_id, item_id, quantity, ordered_at
FROM orders
WHERE customer_id = 7;
