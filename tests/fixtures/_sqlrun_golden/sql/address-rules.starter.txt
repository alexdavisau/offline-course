-- The address rule pack: one rule per question, each query returning the rows that break it.
-- Write each query under its question and end it with a semicolon ;
-- Keep the "-- Question" lines: the check uses them to find your answers.

-- Question 1: postcodes.
-- address_id and postcode of every address whose postcode is missing,
-- isn't exactly four digits, or is outside '2000' to '2999'.


-- Question 2: one address of each kind.
-- For each customer and kind that appear together more than once:
-- the customer's name, the kind, and copies (how many rows).


-- Question 3: addresses that don't fit the customer.
-- address_id and the address's customer_id of every address whose customer
-- doesn't exist in customers, or that is a home address in a different
-- suburb from the customer's.


-- Question 4 (stretch): kinds that aren't allowed.
-- Each kind in use that isn't home, work or postal, once.
