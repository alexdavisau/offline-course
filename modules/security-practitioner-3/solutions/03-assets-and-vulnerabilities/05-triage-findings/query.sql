SELECT f.id, f.asset_tag, f.cvss
FROM findings AS f
JOIN assets AS a
  ON f.asset_tag = a.tag
WHERE f.status = 'open'
  AND f.cvss >= 7
  AND a.internet_facing = 1
ORDER BY f.cvss DESC, f.found_on;
