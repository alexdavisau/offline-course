SELECT item_id, SUM(quantity)
FROM orders
GROUP BY item_id;
