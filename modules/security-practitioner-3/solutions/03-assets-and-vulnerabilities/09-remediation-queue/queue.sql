-- The weekly remediation queue: one query, written below.
-- Columns: id, owner, severity, days_left.
-- Tables: today(day), staff(id, name, left_on),
--   assets(tag, model, kind, assigned_to, returned_on,
--          internet_facing, owner_id),
--   findings(id, asset_tag, cvss, severity, found_on, status).

SELECT f.id,
  s.name AS owner,
  f.severity,
  julianday(f.found_on)
    + CASE f.severity
        WHEN 'critical' THEN 7
        WHEN 'high' THEN 30
        WHEN 'medium' THEN 90
        ELSE 180
      END
    - julianday(t.day) AS days_left
FROM findings AS f
JOIN assets AS a
  ON f.asset_tag = a.tag
LEFT JOIN staff AS s
  ON a.owner_id = s.id
CROSS JOIN today AS t
WHERE f.status = 'open'
  AND days_left <= 7
ORDER BY days_left, f.cvss DESC;
