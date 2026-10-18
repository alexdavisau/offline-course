-- The café contact sheet: three questions, one query each.
-- Write each query under its question and end it with a semicolon ;
-- Keep the three "-- Question" lines: the check uses them to find your answers.

-- Question 1: how to reach each customer.
-- For every customer: name, and contact: their email in small letters,
-- or the words 'no email' where none is recorded.
SELECT name, COALESCE(LOWER(email), 'no email') AS contact
FROM customers;

-- Question 2: the walk-in orders.
-- For every order with no customer: order_id, day (the date only),
-- and note, written like 'walk-in x4' (the words 'walk-in x', then the quantity).
SELECT order_id, date(ordered_at) AS day, 'walk-in x' || quantity AS note
FROM orders
WHERE customer_id IS NULL;

-- Question 3: the summer members.
-- The summer membership drive: everyone who joined from 6 December 2025
-- to 23 February 2026, both days included:
-- name, suburb ('unknown' where it isn't recorded) and joined.
SELECT name, COALESCE(suburb, 'unknown') AS suburb, joined
FROM customers
WHERE joined BETWEEN '2025-12-06' AND '2026-02-23';

