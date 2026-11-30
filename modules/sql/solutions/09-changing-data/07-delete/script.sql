DELETE FROM orders
WHERE ordered_at < '2026-03-02 09:00';
SELECT COUNT(*) AS order_lines FROM orders;
