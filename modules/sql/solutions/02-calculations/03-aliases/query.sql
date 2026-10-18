SELECT name AS item, price + 1 AS new_price
FROM items
WHERE category = 'tea';
