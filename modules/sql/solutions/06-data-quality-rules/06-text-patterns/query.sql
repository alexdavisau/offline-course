SELECT address_id, postcode
FROM addresses
WHERE postcode NOT GLOB '[0-9][0-9][0-9][0-9]';
