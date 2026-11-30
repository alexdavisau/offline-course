-- The reporting layer: three steps,
-- then a question for it.
-- Write each step's statements
-- under its comment.

-- Step 1: a view called order_lines.
-- One row per order line: order_id,
-- day, customer (the name; walk-ins
-- have none), item (the name),
-- category, quantity and amount
-- (quantity times price).
CREATE VIEW order_lines AS
SELECT o.order_id,
  date(o.ordered_at) AS day,
  c.name AS customer,
  i.name AS item,
  i.category,
  o.quantity,
  o.quantity * i.price AS amount
FROM orders AS o
JOIN items AS i ON o.item_id = i.item_id
LEFT JOIN customers AS c ON o.customer_id = c.customer_id;

-- Step 2: a view called category_days,
-- built on order_lines. One row per
-- day and category: day, category
-- and takings.
CREATE VIEW category_days AS
SELECT day, category, SUM(amount) AS takings
FROM order_lines
GROUP BY day, category;

-- Step 3: an index, so that looking
-- orders up by time doesn't read
-- every order.
CREATE INDEX orders_by_time ON orders (ordered_at);

-- The question: Saturday 14 March,
-- by category, biggest first.
SELECT category, takings
FROM category_days
WHERE day = '2026-03-14'
ORDER BY takings DESC;
