SELECT COUNT(*) - COUNT(DISTINCT customer_id || '-' || kind) AS surplus
FROM addresses;
