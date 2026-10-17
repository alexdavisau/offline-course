-- How big is the board pack's feed?
SELECT COUNT(*), COUNT(DISTINCT customer_id)
FROM board_pack_customers;
