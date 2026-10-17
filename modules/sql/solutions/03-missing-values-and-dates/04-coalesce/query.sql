SELECT name, COALESCE(suburb, 'unknown') AS suburb
FROM customers;
