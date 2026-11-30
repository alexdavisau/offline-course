-- Trends for the monthly pack:
-- three questions, one query each.
-- Write each query under its
-- question; end it with ;
-- Keep the three "-- Question"
-- lines: the check uses them.

-- Question 1: day-on-day change.
-- day, takings and change (today's
-- takings minus the day before's).
WITH daily AS (
  SELECT date(o.ordered_at) AS day,
    SUM(o.quantity * i.price) AS takings
  FROM orders AS o
  JOIN items AS i ON o.item_id = i.item_id
  GROUP BY date(o.ordered_at)
)
SELECT day, takings,
  takings - LAG(takings) OVER (ORDER BY day) AS change
FROM daily;

-- Question 2: the best seller in
-- each category.
-- category, name and units of the
-- item with the most units sold.
WITH item_units AS (
  SELECT i.category, i.name, SUM(o.quantity) AS units
  FROM orders AS o
  JOIN items AS i ON o.item_id = i.item_id
  GROUP BY i.item_id
),
ranked AS (
  SELECT category, name, units,
    RANK() OVER (PARTITION BY category ORDER BY units DESC) AS place
  FROM item_units
)
SELECT category, name, units
FROM ranked
WHERE place = 1;

-- Question 3: the top two spenders
-- in each suburb.
-- suburb, name, spend and place
-- (1 or 2).
WITH spend AS (
  SELECT c.suburb, c.name, SUM(o.quantity * i.price) AS spend
  FROM orders AS o
  JOIN customers AS c ON o.customer_id = c.customer_id
  JOIN items AS i ON o.item_id = i.item_id
  WHERE c.suburb IS NOT NULL
  GROUP BY c.customer_id
),
ranked AS (
  SELECT suburb, name, spend,
    RANK() OVER (PARTITION BY suburb ORDER BY spend DESC) AS place
  FROM spend
)
SELECT suburb, name, spend, place
FROM ranked
WHERE place <= 2;
