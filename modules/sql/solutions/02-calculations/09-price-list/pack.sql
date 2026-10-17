-- The café price list: three questions, one query each.
-- Write each query under its question and end it with a semicolon ;
-- Keep the three "-- Question" lines: the check uses them to find your answers.

-- Question 1: the price list with GST.
-- For every item: item (its name), price, and price_with_gst
-- (the price plus 10% GST, rounded to 2 decimal places).
SELECT name AS item, price, ROUND(price * 1.1, 2) AS price_with_gst
FROM items;

-- Question 2: the price bands.
-- For every item: item (its name), and band:
-- 'budget' under $5, 'standard' from $5 up to (not including) $12.50,
-- 'premium' $12.50 or more.
SELECT name AS item,
       CASE WHEN price < 5 THEN 'budget'
            WHEN price < 12.5 THEN 'standard'
            ELSE 'premium'
       END AS band
FROM items;

-- Question 3: the bands in each category.
-- Each different pair of category and band, once each.
SELECT DISTINCT category,
       CASE WHEN price < 5 THEN 'budget'
            WHEN price < 12.5 THEN 'standard'
            ELSE 'premium'
       END AS band
FROM items;
