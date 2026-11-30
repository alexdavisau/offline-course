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


-- Step 2: a view called category_days,
-- built on order_lines. One row per
-- day and category: day, category
-- and takings.


-- Step 3: an index, so that looking
-- orders up by time doesn't read
-- every order.


-- The question: Saturday 14 March,
-- by category, biggest first.
