SELECT 'postcode missing' AS rule, COUNT(*) AS bad_rows FROM addresses WHERE postcode IS NULL
UNION ALL
SELECT 'not a home address', COUNT(*) FROM addresses WHERE kind <> 'home'
UNION ALL
SELECT 'future date', COUNT(*) FROM addresses WHERE updated_at > '2026-03-16';
