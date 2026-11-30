WITH daily AS (
  SELECT date(ordered_at) AS day,
    COUNT(*) AS order_lines
  FROM orders
  GROUP BY date(ordered_at)
)
SELECT day, order_lines,
  LEAD(order_lines) OVER (ORDER BY day) AS next_day_lines
FROM daily;
