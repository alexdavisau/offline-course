SELECT name, suburb
FROM customers
WHERE suburb <> 'Newtown' OR suburb IS NULL;
