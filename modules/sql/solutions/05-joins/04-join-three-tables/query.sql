SELECT o.order_id, c.name AS customer, i.name AS item
FROM orders AS o
JOIN customers AS c ON o.customer_id = c.customer_id
JOIN items AS i ON o.item_id = i.item_id
WHERE o.order_id >= 11 AND o.order_id <= 15;
