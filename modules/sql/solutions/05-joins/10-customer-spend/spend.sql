-- The customer spend report: three questions, one query each.
-- Write each query under its question and end it with a semicolon ;
-- Keep the three "-- Question" lines: the check uses them to find your answers.

-- Question 1: spend per customer.
-- One row per customer who has ordered: name, and spend (the total of
-- quantity times price over their order lines).
SELECT c.name AS name, SUM(o.quantity * i.price) AS spend
FROM orders AS o
JOIN customers AS c ON o.customer_id = c.customer_id
JOIN items AS i ON o.item_id = i.item_id
GROUP BY c.customer_id;

-- Question 2: customers who never ordered.
-- customer_id and name of every customer with no order at all.
SELECT c.customer_id, c.name
FROM customers AS c
LEFT JOIN orders AS o ON o.customer_id = c.customer_id
WHERE o.order_id IS NULL;

-- Question 3: members per suburb.
-- For each suburb with a home address: suburb, and members (how many
-- different customers have a home address there). Count only customers
-- who exist in customers.
SELECT a.suburb AS suburb, COUNT(DISTINCT c.customer_id) AS members
FROM addresses AS a
JOIN customers AS c ON a.customer_id = c.customer_id
WHERE a.kind = 'home'
GROUP BY a.suburb;
