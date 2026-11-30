-- The loyalty table: five steps.
-- Write each step's statements
-- under its comment.

-- Step 1: make the table.
-- loyalty: customer_id (the key),
-- points (a whole number, always
-- there, never below 0) and tier
-- (text, always there).
CREATE TABLE loyalty (
  customer_id INTEGER PRIMARY KEY,
  points      INTEGER NOT NULL CHECK (points >= 0),
  tier        TEXT NOT NULL
);

BEGIN;

-- Step 2: load it.
-- One row per customer who has
-- ordered: 0 points, tier bronze.
INSERT INTO loyalty (customer_id, points, tier)
SELECT DISTINCT customer_id, 0, 'bronze'
FROM orders
WHERE customer_id IS NOT NULL;

-- Step 3: award points.
-- 10 points for every dollar
-- each member has spent.
UPDATE loyalty
SET points = (
  SELECT 10 * SUM(o.quantity * i.price)
  FROM orders AS o
  JOIN items AS i ON i.item_id = o.item_id
  WHERE o.customer_id = loyalty.customer_id
);

-- Step 4: set the tiers.
-- gold: 900 points or more;
-- silver: 500 to 899.
UPDATE loyalty SET tier = 'gold' WHERE points >= 900;
UPDATE loyalty SET tier = 'silver' WHERE points >= 500 AND points < 900;

-- Step 5: remove members with
-- no email on file.
DELETE FROM loyalty
WHERE customer_id IN (
  SELECT customer_id FROM customers WHERE email IS NULL
);

COMMIT;

SELECT * FROM loyalty;
