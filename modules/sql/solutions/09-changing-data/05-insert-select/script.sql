-- The table is made for you:
CREATE TABLE regulars (
  customer_id INTEGER PRIMARY KEY,
  name        TEXT NOT NULL,
  order_lines INTEGER NOT NULL
);

-- Fill it below.
INSERT INTO regulars (customer_id, name, order_lines)
SELECT c.customer_id, c.name, COUNT(*)
FROM customers AS c
JOIN orders AS o
  ON o.customer_id = c.customer_id
GROUP BY c.customer_id
HAVING COUNT(*) >= 7;
SELECT * FROM regulars;
