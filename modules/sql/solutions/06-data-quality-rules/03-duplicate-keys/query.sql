SELECT customer_id, kind, COUNT(*) AS copies
FROM addresses
GROUP BY customer_id, kind
HAVING COUNT(*) > 1;
