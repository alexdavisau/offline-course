-- The cafe dataset for the SQL module: a small cafe in Sydney's inner west.
-- Original, made-up data. Shared by every SQL lesson (sql_rows seed, and Run).
--
-- customers  one row per loyalty-card customer
-- items      one row per thing on the menu; price in dollars
-- orders     one row per line on a docket: who (NULL = walk-in, no card),
--            which item, how many, when, and how it was paid for
-- addresses  zero or more addresses per customer (home, work or postal)
--
-- Things later chapters lean on (chapter 1 lessons don't depend on them):
-- - NULLs: two customers have no suburb, three have no email, walk-in orders
--   have no customer_id.
-- - Two different customers are both called 'Sam Lee' (ids 3 and 10).
-- - Customer 20 has never ordered; item 19 (Matcha latte) has never been ordered.
-- - One email is in capitals; one item name has an apostrophe.
-- - Within the food category every price is different, and no two orders share
--   an ordered_at, so ORDER BY price (food) and ORDER BY ordered_at have no ties.
-- - addresses is one-to-many with customers: customers 1, 10, 12 and 14 have two
--   address rows (customer 12's home address is entered twice), and 10 customers
--   have none. It deliberately holds one bad row of each kind for the data quality
--   chapters. Address 15 is the only postal address and sits on the lower postcode
--   boundary ('2000'). "Today" for timeliness exercises is fixed at 2026-03-16.

CREATE TABLE customers (
  customer_id INTEGER PRIMARY KEY,
  name        TEXT NOT NULL,
  suburb      TEXT,
  email       TEXT,
  joined      TEXT NOT NULL  -- YYYY-MM-DD
);

CREATE TABLE items (
  item_id  INTEGER PRIMARY KEY,
  name     TEXT NOT NULL,
  category TEXT NOT NULL,     -- coffee, tea, cold drinks or food
  price    REAL NOT NULL      -- dollars
);

CREATE TABLE orders (
  order_id    INTEGER PRIMARY KEY,
  customer_id INTEGER REFERENCES customers (customer_id),
  item_id     INTEGER NOT NULL REFERENCES items (item_id),
  quantity    INTEGER NOT NULL,
  ordered_at  TEXT NOT NULL,  -- YYYY-MM-DD HH:MM, Sydney time
  paid_by     TEXT NOT NULL   -- card or cash
);

INSERT INTO customers (customer_id, name, suburb, email, joined) VALUES
  (1, 'Mia Thompson', 'Newtown', 'mia.t@example.com', '2025-02-14'),
  (2, 'Oliver Nguyen', 'Glebe', 'oliver.nguyen@example.net', '2025-03-03'),
  (3, 'Sam Lee', 'Marrickville', 'sam.lee@example.com', '2025-03-21'),
  (4, 'Aisha Rahman', 'Enmore', NULL, '2025-04-09'),
  (5, 'Jack O''Brien', 'Newtown', 'jack.ob@example.com', '2025-05-01'),
  (6, 'Priya Natarajan', 'Stanmore', 'PRIYA.N@EXAMPLE.COM', '2025-05-27'),
  (7, 'Lucas Rossi', 'Camperdown', 'lucas.rossi@example.net', '2025-06-18'),
  (8, 'Grace Kim', NULL, 'grace.kim@example.com', '2025-07-07'),
  (9, 'Noah Williams', 'Erskineville', 'noah.w@example.com', '2025-07-30'),
  (10, 'Sam Lee', 'Glebe', 'samlee88@example.net', '2025-08-22'),
  (11, 'Chloe Martin', 'Newtown', NULL, '2025-09-10'),
  (12, 'Ethan Brown', 'Marrickville', 'ethan.brown@example.com', '2025-10-02'),
  (13, 'Zara Ali', 'Enmore', 'zara.ali@example.com', '2025-10-29'),
  (14, 'Leo Fischer', 'Glebe', 'leo.f@example.net', '2025-11-15'),
  (15, 'Ruby Walker', NULL, 'ruby.walker@example.com', '2025-12-06'),
  (16, 'Hamish Campbell', 'Stanmore', 'hamish.c@example.com', '2026-01-12'),
  (17, 'Isla Chen', 'Newtown', 'isla.chen@example.net', '2026-01-28'),
  (18, 'Mateo Garcia', 'Erskineville', NULL, '2026-02-09'),
  (19, 'Hana Sato', 'Camperdown', 'hana.sato@example.com', '2026-02-23'),
  (20, 'Tom Davies', 'Marrickville', 'tom.davies@example.net', '2026-03-01');

INSERT INTO items (item_id, name, category, price) VALUES
  (1, 'Flat white', 'coffee', 5.00),
  (2, 'Long black', 'coffee', 4.50),
  (3, 'Cappuccino', 'coffee', 5.00),
  (4, 'Latte', 'coffee', 5.00),
  (5, 'Mocha', 'coffee', 5.50),
  (6, 'Piccolo', 'coffee', 4.00),
  (7, 'English breakfast', 'tea', 4.50),
  (8, 'Peppermint tea', 'tea', 4.50),
  (9, 'Chai latte', 'tea', 5.50),
  (10, 'Iced coffee', 'cold drinks', 7.00),
  (11, 'Fresh orange juice', 'cold drinks', 6.50),
  (12, 'Lemon lime bitters', 'cold drinks', 6.00),
  (13, 'Nan''s banana bread', 'food', 6.50),
  (14, 'Ham and cheese croissant', 'food', 8.50),
  (15, 'Avocado toast', 'food', 16.00),
  (16, 'Bacon and egg roll', 'food', 12.50),
  (17, 'Almond croissant', 'food', 7.00),
  (18, 'Blueberry muffin', 'food', 5.00),
  (19, 'Matcha latte', 'tea', 6.00);

INSERT INTO orders (order_id, customer_id, item_id, quantity, ordered_at, paid_by) VALUES
  (1, NULL, 16, 4, '2026-03-02 07:07', 'card'),
  (2, NULL, 18, 3, '2026-03-02 07:11', 'card'),
  (3, 19, 7, 1, '2026-03-02 09:12', 'card'),
  (4, 4, 3, 1, '2026-03-02 10:45', 'cash'),
  (5, 10, 1, 3, '2026-03-02 12:02', 'card'),
  (6, 11, 4, 1, '2026-03-02 13:05', 'cash'),
  (7, 10, 1, 1, '2026-03-02 14:28', 'card'),
  (8, 12, 7, 1, '2026-03-03 07:30', 'card'),
  (9, 6, 16, 2, '2026-03-03 08:19', 'card'),
  (10, 12, 4, 1, '2026-03-03 09:27', 'card'),
  (11, 3, 8, 2, '2026-03-03 09:46', 'card'),
  (12, 18, 2, 2, '2026-03-03 10:30', 'card'),
  (13, 17, 2, 2, '2026-03-03 10:38', 'card'),
  (14, 7, 17, 1, '2026-03-03 11:57', 'card'),
  (15, 8, 14, 3, '2026-03-03 14:25', 'card'),
  (16, NULL, 1, 1, '2026-03-04 08:10', 'card'),
  (17, 1, 18, 1, '2026-03-04 09:45', 'card'),
  (18, 13, 4, 2, '2026-03-04 11:01', 'card'),
  (19, 3, 16, 2, '2026-03-04 12:00', 'card'),
  (20, 5, 1, 2, '2026-03-04 12:33', 'card'),
  (21, 1, 4, 2, '2026-03-04 12:36', 'card'),
  (22, NULL, 4, 1, '2026-03-04 14:24', 'card'),
  (23, 11, 11, 1, '2026-03-05 07:54', 'card'),
  (24, 12, 15, 1, '2026-03-05 09:39', 'card'),
  (25, 9, 18, 1, '2026-03-05 10:02', 'card'),
  (26, 12, 4, 2, '2026-03-05 11:45', 'card'),
  (27, 16, 13, 1, '2026-03-05 12:26', 'card'),
  (28, 18, 17, 1, '2026-03-05 12:38', 'card'),
  (29, 14, 1, 1, '2026-03-05 13:11', 'card'),
  (30, 15, 6, 1, '2026-03-05 13:59', 'cash'),
  (31, NULL, 1, 1, '2026-03-05 14:10', 'card'),
  (32, 17, 3, 1, '2026-03-06 10:05', 'card'),
  (33, 4, 17, 1, '2026-03-06 10:27', 'card'),
  (34, 2, 1, 1, '2026-03-06 10:34', 'card'),
  (35, 19, 3, 3, '2026-03-06 10:36', 'card'),
  (36, 14, 10, 1, '2026-03-06 10:53', 'cash'),
  (37, 4, 1, 3, '2026-03-06 12:19', 'card'),
  (38, 10, 8, 2, '2026-03-06 13:39', 'card'),
  (39, 17, 2, 4, '2026-03-06 14:01', 'card'),
  (40, NULL, 16, 1, '2026-03-06 14:06', 'card'),
  (41, 17, 15, 3, '2026-03-07 07:34', 'cash'),
  (42, 5, 1, 1, '2026-03-07 08:19', 'card'),
  (43, 14, 13, 1, '2026-03-07 08:40', 'card'),
  (44, 5, 5, 2, '2026-03-07 09:53', 'card'),
  (45, 13, 9, 1, '2026-03-07 10:38', 'card'),
  (46, 17, 5, 1, '2026-03-07 12:21', 'card'),
  (47, 3, 13, 1, '2026-03-07 13:41', 'card'),
  (48, 12, 15, 1, '2026-03-07 14:04', 'card'),
  (49, 2, 4, 1, '2026-03-07 14:25', 'cash'),
  (50, 11, 6, 1, '2026-03-08 07:13', 'cash'),
  (51, 7, 1, 1, '2026-03-08 08:23', 'card'),
  (52, 16, 3, 2, '2026-03-08 08:50', 'cash'),
  (53, 6, 14, 3, '2026-03-08 09:52', 'card'),
  (54, 19, 3, 1, '2026-03-08 10:21', 'cash'),
  (55, 18, 9, 3, '2026-03-08 10:25', 'cash'),
  (56, 5, 2, 2, '2026-03-08 10:37', 'card'),
  (57, 4, 4, 1, '2026-03-08 10:47', 'card'),
  (58, 4, 1, 1, '2026-03-08 13:48', 'card'),
  (59, 4, 11, 1, '2026-03-09 07:53', 'card'),
  (60, 4, 9, 4, '2026-03-09 08:34', 'card'),
  (61, 19, 6, 1, '2026-03-09 09:47', 'card'),
  (62, NULL, 13, 3, '2026-03-09 10:50', 'cash'),
  (63, 8, 4, 1, '2026-03-09 10:52', 'card'),
  (64, 8, 17, 4, '2026-03-09 11:08', 'card'),
  (65, 2, 1, 1, '2026-03-09 11:32', 'card'),
  (66, 14, 11, 3, '2026-03-09 12:16', 'card'),
  (67, 10, 1, 1, '2026-03-09 13:17', 'card'),
  (68, 16, 13, 2, '2026-03-09 13:26', 'cash'),
  (69, NULL, 4, 3, '2026-03-10 07:27', 'card'),
  (70, 9, 1, 1, '2026-03-10 08:05', 'card'),
  (71, 16, 13, 4, '2026-03-10 09:57', 'card'),
  (72, 12, 11, 1, '2026-03-10 10:46', 'card'),
  (73, 4, 3, 3, '2026-03-10 11:12', 'card'),
  (74, 18, 1, 1, '2026-03-10 12:52', 'card'),
  (75, 17, 6, 2, '2026-03-10 13:45', 'card'),
  (76, 8, 1, 1, '2026-03-10 14:16', 'cash'),
  (77, 3, 4, 1, '2026-03-10 14:29', 'card'),
  (78, 10, 9, 2, '2026-03-10 14:41', 'card'),
  (79, 18, 17, 2, '2026-03-11 07:01', 'card'),
  (80, 12, 1, 4, '2026-03-11 08:13', 'card'),
  (81, NULL, 7, 1, '2026-03-11 08:45', 'card'),
  (82, 13, 1, 1, '2026-03-11 09:08', 'card'),
  (83, 12, 3, 2, '2026-03-11 10:57', 'card'),
  (84, 4, 12, 2, '2026-03-11 13:21', 'card'),
  (85, 19, 14, 1, '2026-03-11 13:30', 'card'),
  (86, 6, 1, 1, '2026-03-11 13:54', 'card'),
  (87, 11, 14, 1, '2026-03-11 14:32', 'cash'),
  (88, NULL, 7, 1, '2026-03-11 14:35', 'card'),
  (89, 9, 4, 1, '2026-03-12 09:46', 'card'),
  (90, 6, 4, 1, '2026-03-12 10:05', 'cash'),
  (91, 16, 9, 3, '2026-03-12 10:39', 'card'),
  (92, 6, 11, 1, '2026-03-12 11:37', 'card'),
  (93, 17, 8, 2, '2026-03-12 11:38', 'card'),
  (94, 10, 1, 1, '2026-03-12 11:58', 'card'),
  (95, 17, 1, 1, '2026-03-12 12:43', 'cash'),
  (96, 6, 12, 2, '2026-03-12 12:47', 'card'),
  (97, 7, 18, 1, '2026-03-12 14:58', 'card'),
  (98, 14, 1, 1, '2026-03-12 14:59', 'card'),
  (99, 12, 1, 1, '2026-03-13 07:16', 'cash'),
  (100, 2, 9, 2, '2026-03-13 07:25', 'card'),
  (101, 10, 2, 1, '2026-03-13 07:39', 'card'),
  (102, 8, 1, 2, '2026-03-13 09:39', 'card'),
  (103, 2, 13, 2, '2026-03-13 10:45', 'card'),
  (104, 7, 1, 1, '2026-03-13 11:15', 'card'),
  (105, 3, 5, 2, '2026-03-13 11:31', 'cash'),
  (106, 1, 2, 3, '2026-03-13 13:43', 'card'),
  (107, 18, 6, 2, '2026-03-13 14:14', 'card'),
  (108, 13, 2, 4, '2026-03-13 14:59', 'card'),
  (109, 16, 7, 4, '2026-03-14 08:26', 'card'),
  (110, 8, 13, 1, '2026-03-14 09:50', 'card'),
  (111, 3, 2, 1, '2026-03-14 11:24', 'card'),
  (112, 19, 2, 2, '2026-03-14 11:29', 'card'),
  (113, 3, 17, 3, '2026-03-14 11:35', 'card'),
  (114, 2, 10, 1, '2026-03-14 14:32', 'card'),
  (115, 11, 17, 1, '2026-03-14 14:52', 'card'),
  (116, NULL, 16, 3, '2026-03-15 08:06', 'card'),
  (117, 6, 18, 1, '2026-03-15 08:18', 'card'),
  (118, 1, 18, 3, '2026-03-15 08:24', 'cash'),
  (119, 4, 12, 1, '2026-03-15 08:48', 'card'),
  (120, 1, 8, 2, '2026-03-15 10:24', 'card'),
  (121, 12, 2, 1, '2026-03-15 11:26', 'card'),
  (122, 15, 3, 1, '2026-03-15 12:41', 'card'),
  (123, 15, 4, 2, '2026-03-15 14:09', 'cash'),
  (124, NULL, 8, 2, '2026-03-15 14:48', 'card');

-- addresses  zero or more addresses per customer: kind is home, work or postal.
--            Deliberately messy (the data quality chapters): address 11 has no
--            customer (25), 7 and 8 are the same home address twice, 10 has an
--            unknown kind, 9 is out of range and 12 is the wrong shape for a
--            postcode, 14 has no postcode, 6 disagrees with the customer's suburb,
--            3, 7 and 8 are stale, 13 is dated in the future and 12 predates its
--            customer. 15 is the only postal address, on the lower postcode
--            boundary ('2000'), for a customer (14) who also has a home address.
--            No REFERENCES clause: address 11 would break an enforced foreign key.
CREATE TABLE addresses (
  address_id  INTEGER PRIMARY KEY,
  customer_id INTEGER NOT NULL,
  kind        TEXT NOT NULL,   -- home, work or postal
  suburb      TEXT NOT NULL,
  postcode    TEXT,            -- 4 digits, NSW 2000-2999
  updated_at  TEXT NOT NULL    -- YYYY-MM-DD
);

INSERT INTO addresses (address_id, customer_id, kind, suburb, postcode, updated_at) VALUES
  (1, 1, 'home', 'Newtown', '2042', '2026-01-10'),
  (2, 1, 'work', 'Surry Hills', '2010', '2026-02-02'),
  (3, 3, 'home', 'Marrickville', '2204', '2025-11-05'),
  (4, 10, 'home', 'Glebe', '2037', '2026-01-20'),
  (5, 10, 'work', 'Redfern', '2016', '2026-02-14'),
  (6, 7, 'home', 'Newtown', '2042', '2026-01-05'),
  (7, 12, 'home', 'Marrickville', '2204', '2025-12-12'),
  (8, 12, 'home', 'Marrickville', '2204', '2025-12-12'),
  (9, 14, 'home', 'Glebe', '3000', '2026-02-20'),
  (10, 16, 'holiday', 'Stanmore', '2048', '2026-02-11'),
  (11, 25, 'home', 'Burwood', '2134', '2026-02-01'),
  (12, 19, 'home', 'Camperdown', '20500', '2026-02-10'),
  (13, 2, 'home', 'Glebe', '2037', '2027-01-05'),
  (14, 13, 'home', 'Enmore', NULL, '2026-03-02'),
  (15, 14, 'postal', 'Haymarket', '2000', '2026-03-01');
