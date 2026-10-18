SELECT name, ROUND(price / 3, 2)
FROM items
WHERE category = 'food';
