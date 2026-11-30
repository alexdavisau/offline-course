SELECT name, category, price,
  MAX(price) OVER (PARTITION BY category) - price AS below_top
FROM items;
