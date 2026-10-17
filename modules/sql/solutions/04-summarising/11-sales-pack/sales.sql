-- The café sales pack: three questions, one query each.
-- Write each query under its question and end it with a semicolon ;
-- Keep the three "-- Question" lines: the check uses them to find your answers.

-- Question 1: sales by day.
-- One row per day: day (the date), orders (how many orders),
-- and units (the total quantity).
SELECT date(ordered_at) AS day, COUNT(*) AS orders, SUM(quantity) AS units
FROM orders
GROUP BY date(ordered_at);

-- Question 2: the busy days.
-- The days on which 16 or more units were sold: day and units.
SELECT date(ordered_at) AS day, SUM(quantity) AS units
FROM orders
GROUP BY date(ordered_at)
HAVING SUM(quantity) >= 16;

-- Question 3: the walk-in days.
-- The days with 2 or more walk-in orders (orders with no customer): day and walk_ins.
SELECT date(ordered_at) AS day, COUNT(*) AS walk_ins
FROM orders
WHERE customer_id IS NULL
GROUP BY date(ordered_at)
HAVING COUNT(*) >= 2;

