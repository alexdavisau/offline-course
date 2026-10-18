SELECT address_id, postcode
FROM addresses
WHERE postcode NOT BETWEEN '2000' AND '2999';
