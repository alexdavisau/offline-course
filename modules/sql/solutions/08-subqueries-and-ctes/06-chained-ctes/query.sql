WITH customer_spend AS (
  SELECT c.customer_id, c.name, SUM(o.quantity * i.price) AS spend
  FROM orders AS o
  JOIN customers AS c ON o.customer_id = c.customer_id
  JOIN items AS i ON o.item_id = i.item_id
  GROUP BY c.customer_id
),
average_spend AS (
  SELECT AVG(spend) AS avg_spend FROM customer_spend
)
SELECT name, spend
FROM customer_spend
WHERE spend > (SELECT avg_spend FROM average_spend);
