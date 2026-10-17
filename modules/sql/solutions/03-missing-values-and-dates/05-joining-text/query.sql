SELECT name || ' (' || suburb || ')' AS badge
FROM customers
WHERE suburb IS NOT NULL;
