SELECT o.ordered_at, i.name
FROM orders AS o
JOIN customers AS c ON o.customer_id = c.customer_id
JOIN items AS i ON o.item_id = i.item_id
WHERE c.customer_id = 10;
