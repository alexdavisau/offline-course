SELECT order_id, ordered_at
FROM orders
WHERE paid_by = 'cash'
  AND ordered_at >= '2026-03-07' AND ordered_at < '2026-03-09';
