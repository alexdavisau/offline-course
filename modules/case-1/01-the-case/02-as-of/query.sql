-- The tile's own query: what the dashboard shows as "On-time deliveries today".
SELECT pct
FROM ontime_daily
ORDER BY day DESC
LIMIT 1;
