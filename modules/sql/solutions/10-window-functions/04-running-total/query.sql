WITH daily AS (
  SELECT date(o.ordered_at) AS day,
    SUM(o.quantity * i.price) AS takings
  FROM orders AS o
  JOIN items AS i
    ON o.item_id = i.item_id
  GROUP BY date(o.ordered_at)
)
SELECT day, takings,
  SUM(takings) OVER (ORDER BY day) AS running_total
FROM daily;
