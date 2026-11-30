SELECT name, price,
  ROW_NUMBER() OVER (ORDER BY price DESC) AS position
FROM items
WHERE category = 'food';
