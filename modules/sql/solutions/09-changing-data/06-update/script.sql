UPDATE items
SET price = price + 0.5
WHERE category = 'coffee';
SELECT name, price
FROM items
WHERE category = 'coffee';
