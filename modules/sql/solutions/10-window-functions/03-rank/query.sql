SELECT c.customer_id, c.name,
  COUNT(*) AS order_lines,
  RANK() OVER (ORDER BY COUNT(*) DESC) AS place
FROM customers AS c
JOIN orders AS o
  ON o.customer_id = c.customer_id
GROUP BY c.customer_id
HAVING COUNT(*) >= 6;
