SELECT a.name, s.name AS owner
FROM accounts AS a
LEFT JOIN staff AS s
  ON a.owner_id = s.id
CROSS JOIN today AS t
WHERE a.active = 1
  AND (s.id IS NULL OR s.left_on < t.day)
ORDER BY a.name;
