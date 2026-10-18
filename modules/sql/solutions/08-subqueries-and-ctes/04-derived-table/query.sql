SELECT ROUND(AVG(t.lines), 1) AS average_lines
FROM (
  SELECT customer_id, COUNT(*) AS lines
  FROM orders
  WHERE customer_id IS NOT NULL
  GROUP BY customer_id
) AS t;
