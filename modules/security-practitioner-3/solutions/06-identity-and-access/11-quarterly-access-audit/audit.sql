-- The quarterly access audit: one query, written below.
-- Columns: name, reason.
-- Tables: today(day), staff(id, name, left_on),
--   accounts(name, owner_id, privileged, active, jit),
--   reviews(account, reviewed_on).

SELECT a.name,
  CASE
    WHEN s.left_on < t.day THEN 'leaver'
    WHEN s.id IS NULL THEN 'no owner'
    WHEN a.privileged = 1
      AND (MAX(r.reviewed_on) IS NULL
        OR julianday(t.day)
          - julianday(MAX(r.reviewed_on)) > 90)
      THEN 'admin not reviewed'
    WHEN a.privileged = 1 AND a.jit = 0
      THEN 'standing admin'
  END AS reason
FROM accounts AS a
CROSS JOIN today AS t
LEFT JOIN staff AS s
  ON a.owner_id = s.id
LEFT JOIN reviews AS r
  ON r.account = a.name
WHERE a.active = 1
GROUP BY a.name
HAVING reason IS NOT NULL
ORDER BY
  CASE reason
    WHEN 'leaver' THEN 1
    WHEN 'no owner' THEN 2
    WHEN 'admin not reviewed' THEN 3
    ELSE 4
  END,
  a.name;
