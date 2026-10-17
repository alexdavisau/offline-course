SELECT MIN(ordered_at), MAX(ordered_at)
FROM orders
WHERE paid_by = 'cash';
