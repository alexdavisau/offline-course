SELECT SUM(quantity), ROUND(AVG(quantity), 2)
FROM orders
WHERE item_id = 4;
