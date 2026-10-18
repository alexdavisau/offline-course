-- The accusation. Fill in each line after the colon.
-- Keep the labels: the check reads them.
--
-- deprecated table: customers_v1
-- column that stopped updating: status
-- table that doubled customers: addresses
-- inbox the alerts went to: crm-migration@bellbird.example
-- owner who was never told: Finance reporting lead
--
-- Corrected count: under these lines, write one query that
-- calculates the true number of active customers. End it with a semicolon.

SELECT COUNT(*)
FROM customers
WHERE status = 'active';

-- Stretch (optional): under these lines, write one query that shows the
-- corrected slide: active customers by region, one row per region.
-- Outline: start from your corrected count, join addresses as the feed
-- does, keep only supply addresses, and group by region (clue 4).

SELECT a.region, COUNT(*)
FROM customers c
JOIN addresses a ON a.customer_id = c.customer_id
WHERE c.status = 'active'
  AND a.address_type = 'supply'
GROUP BY a.region;
