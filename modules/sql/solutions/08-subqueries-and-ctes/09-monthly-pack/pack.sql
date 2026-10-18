-- The monthly pack: three
-- questions, one query each.
-- Write each query under its
-- question; end it with ;
-- Keep the three "-- Question"
-- lines: the check uses them.

-- Question 1: the top spender
-- in each suburb.
-- suburb, name and spend (total
-- of quantity times price) of
-- each suburb's top spender.
WITH customer_spend AS (
  SELECT c.customer_id, c.name, c.suburb, SUM(o.quantity * i.price) AS spend
  FROM orders AS o
  JOIN customers AS c ON o.customer_id = c.customer_id
  JOIN items AS i ON o.item_id = i.item_id
  GROUP BY c.customer_id
),
top_spend AS (
  SELECT suburb, MAX(spend) AS top
  FROM customer_spend
  WHERE suburb IS NOT NULL
  GROUP BY suburb
)
SELECT s.suburb, s.name, s.spend
FROM customer_spend AS s
JOIN top_spend AS t ON t.suburb = s.suburb AND t.top = s.spend;

-- Question 2: suburbs above
-- the average suburb.
-- suburb and sales (total spend
-- of its customers), where sales
-- beat the average suburb's.
WITH suburb_sales AS (
  SELECT c.suburb, SUM(o.quantity * i.price) AS sales
  FROM orders AS o
  JOIN customers AS c ON o.customer_id = c.customer_id
  JOIN items AS i ON o.item_id = i.item_id
  WHERE c.suburb IS NOT NULL
  GROUP BY c.suburb
),
average_sales AS (
  SELECT AVG(sales) AS avg_sales FROM suburb_sales
)
SELECT suburb, sales
FROM suburb_sales
WHERE sales > (SELECT avg_sales FROM average_sales);

-- Question 3: customers who
-- never ordered food.
-- customer_id and name of each
-- customer who has ordered,
-- but never from food.
SELECT c.customer_id, c.name
FROM customers AS c
WHERE EXISTS (
  SELECT 1 FROM orders AS o
  WHERE o.customer_id = c.customer_id
)
AND NOT EXISTS (
  SELECT 1 FROM orders AS o
  JOIN items AS i ON o.item_id = i.item_id
  WHERE o.customer_id = c.customer_id AND i.category = 'food'
);
