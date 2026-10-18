-- The address rule pack: one rule per question, each query returning the rows that break it.
-- Write each query under its question and end it with a semicolon ;
-- Keep the "-- Question" lines: the check uses them to find your answers.

-- Question 1: postcodes.
-- address_id and postcode of every address whose postcode is missing,
-- isn't exactly four digits, or is outside '2000' to '2999'.
SELECT address_id, postcode
FROM addresses
WHERE postcode IS NULL
   OR postcode NOT GLOB '[0-9][0-9][0-9][0-9]'
   OR postcode NOT BETWEEN '2000' AND '2999';

-- Question 2: one address of each kind.
-- For each customer and kind that appear together more than once:
-- the customer's name, the kind, and copies (how many rows).
SELECT c.name, a.kind, COUNT(*) AS copies
FROM addresses AS a
JOIN customers AS c ON c.customer_id = a.customer_id
GROUP BY a.customer_id, a.kind
HAVING COUNT(*) > 1;

-- Question 3: addresses that don't fit the customer.
-- address_id and the address's customer_id of every address whose customer
-- doesn't exist in customers, or that is a home address in a different
-- suburb from the customer's.
SELECT a.address_id, a.customer_id
FROM addresses AS a
LEFT JOIN customers AS c ON c.customer_id = a.customer_id
WHERE c.customer_id IS NULL
   OR (a.kind = 'home' AND a.suburb <> c.suburb);

-- Question 4 (stretch): kinds that aren't allowed.
-- Each kind in use that isn't home, work or postal, once.
SELECT DISTINCT kind
FROM addresses
WHERE kind NOT IN ('home', 'work', 'postal');
