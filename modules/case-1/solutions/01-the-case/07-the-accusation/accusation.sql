-- The accusation. Fill in each line after the colon.
-- Keep the labels: the check reads them.
--
-- day the tile is really showing: 2026-10-19
-- job that gave up: deliveries_load
-- what the freshness check measured: built_at
-- setting that delayed the alert: threshold raised to 12
-- what silenced the alert: muted for 72 hours
--
-- Corrected count: under these lines, write one query that calculates
-- how many deliveries were late from Tuesday 20 to Thursday 22 October.
-- End it with a semicolon.

SELECT SUM(deliveries - on_time)
FROM depot_daily
WHERE day >= '2026-10-20';

-- Stretch (optional): under these lines, write one query that calculates
-- the on-time rate from Tuesday to Thursday, as a percentage.
-- Outline: on-time deliveries divided by all deliveries, times 100.0
-- (write 100.0, not 100, so SQLite keeps the decimals).

SELECT ROUND(100.0 * SUM(on_time) / SUM(deliveries), 1)
FROM depot_daily
WHERE day >= '2026-10-20';
