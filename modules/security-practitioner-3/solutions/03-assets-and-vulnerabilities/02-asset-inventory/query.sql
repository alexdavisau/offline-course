SELECT a.tag, a.model
FROM assets AS a
JOIN staff AS s
  ON a.assigned_to = s.id
WHERE a.kind = 'laptop'
  AND s.left_on IS NOT NULL
  AND (a.returned_on IS NULL
    OR a.returned_on > s.left_on)
ORDER BY a.tag;
