-- The monthly pack: three questions, one query each.
-- Write each query under its question and end it with a semicolon ;
-- Keep the three "-- Question" lines: the check uses them to find your answers.

-- Question 1: the top spender in each suburb.
-- suburb, name and spend (the total of quantity times price over their
-- order lines) of the customer who spends the most in each suburb.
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

-- Question 2: suburbs above the average suburb.
-- suburb and sales (the total spend of the customers who live there),
-- for each suburb whose sales are more than the average suburb's sales.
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

-- Question 3: customers who never ordered food.
-- customer_id and name of every customer who has ordered something,
-- but never anything from the food category.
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
