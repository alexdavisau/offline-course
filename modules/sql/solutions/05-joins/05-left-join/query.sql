SELECT c.name, COUNT(o.order_id) AS order_lines
FROM customers AS c
LEFT JOIN orders AS o ON o.customer_id = c.customer_id
GROUP BY c.customer_id;
