SELECT address_id, kind
FROM addresses
WHERE kind NOT IN ('home', 'work', 'postal');
