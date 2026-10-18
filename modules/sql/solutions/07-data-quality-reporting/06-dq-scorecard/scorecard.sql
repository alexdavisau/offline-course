-- The address data quality scorecard: two questions, one query each.
-- Write each query under its question and end it with a semicolon ;
-- Keep the two "-- Question" lines: the check uses them to find your answers.

-- Question 1: the scorecard.
-- One query, five rows of dimension and bad_rows, labelled exactly:
-- completeness, uniqueness, validity, consistency, timeliness.
SELECT 'completeness' AS dimension, COUNT(*) AS bad_rows
FROM addresses
WHERE postcode IS NULL
UNION ALL
SELECT 'uniqueness', COUNT(*) - COUNT(DISTINCT customer_id || '-' || kind)
FROM addresses
UNION ALL
SELECT 'validity', COUNT(*)
FROM addresses
WHERE kind NOT IN ('home', 'work', 'postal')
   OR postcode NOT GLOB '[0-9][0-9][0-9][0-9]'
   OR postcode NOT BETWEEN '2000' AND '2999'
UNION ALL
SELECT 'consistency', COUNT(*)
FROM addresses AS a
LEFT JOIN customers AS c ON c.customer_id = a.customer_id
WHERE c.customer_id IS NULL
   OR (a.kind = 'home' AND a.suburb <> c.suburb)
UNION ALL
SELECT 'timeliness', COUNT(*)
FROM addresses
WHERE julianday('2026-03-16') - julianday(updated_at) > 90
   OR updated_at > '2026-03-16';

-- Question 2 (stretch): the percentage of addresses with no postcode,
-- rounded to one decimal place.
SELECT ROUND(100.0 * SUM(postcode IS NULL) / COUNT(*), 1) AS missing_pct
FROM addresses;
