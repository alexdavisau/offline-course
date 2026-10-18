-- The café report: three questions, one query each.
-- Write each query under its question and end it with a semicolon ;
-- Keep the three "-- Question" lines: the check uses them to find your answers.

-- Question 1: the food menu.
-- The name and price of every food item, cheapest first.
SELECT name, price
FROM items
WHERE category = 'food'
ORDER BY price;

-- Question 2: cheaper cold drinks and food.
-- The name and price of every item in the cold drinks or food category
-- that costs less than $7.
SELECT name, price
FROM items
WHERE (category = 'cold drinks' OR category = 'food') AND price < 7;

-- Question 3: the latest orders.
-- The order_id and ordered_at of the five most recent orders, newest first.
SELECT order_id, ordered_at
FROM orders
ORDER BY ordered_at DESC
LIMIT 5;
