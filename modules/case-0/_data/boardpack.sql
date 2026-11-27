-- Case 0, "The board pack that counted twice": Bellbird Energy, a made-up
-- community energy retailer in regional NSW. Original data, for training only.
-- The story is set on Monday 12 October 2026; the board meets Thursday 15 October.
--
-- Planted anomalies (see Course_Plans/Cases_0-1.md):
-- 1. customers_v1 is deprecated (31 Mar 2026) but still refreshed nightly for the
--    hardship letters job, so it never looks stale.
-- 2. customers_v1.status stopped being maintained at deprecation: 5 accounts closed
--    since then still read 'active' there.
-- 3. addresses holds postal addresses as well as supply addresses since 1 Jul 2026,
--    so board_pack_customers (a join on customer_id) has 18 customers twice.
-- 4. The monitor that catches the duplicates mails a project inbox nobody reads.
-- 5. Neither change notice reached the board pack's owner (no subscription).
-- Witness: comment 3, from the junior analyst, has no replies.

-- The source system: one row per billing account. The truth.
CREATE TABLE billing_accounts (
  customer_id INTEGER PRIMARY KEY,
  name        TEXT NOT NULL,
  status      TEXT NOT NULL,      -- active or closed
  opened_on   TEXT NOT NULL,      -- YYYY-MM-DD
  closed_on   TEXT                -- NULL while open
);

INSERT INTO billing_accounts VALUES
  (1001, 'Harriet Cole',      'active', '2023-02-11', NULL),
  (1002, 'Dev Ramanan',         'active', '2023-03-02', NULL),
  (1003, 'Lena Kowalski',     'active', '2023-03-19', NULL),
  (1004, 'Marcus Webb',       'closed', '2023-04-05', '2026-04-22'),
  (1005, 'Yuki Tanaka',       'active', '2023-05-14', NULL),
  (1006, 'Bridget O''Neill',  'active', '2023-06-01', NULL),
  (1007, 'Samuel Okafor',     'closed', '2023-06-23', '2026-01-20'),
  (1008, 'Freya Lindqvist',   'active', '2023-07-08', NULL),
  (1009, 'Arjun Mehta',       'active', '2023-08-17', NULL),
  (1010, 'Colleen Murphy',    'active', '2023-09-04', NULL),
  (1011, 'Tran Minh',         'active', '2023-09-30', NULL),
  (1012, 'Oscar Bennett',     'closed', '2023-10-12', '2026-05-30'),
  (1013, 'Imogen Hart',       'active', '2023-11-06', NULL),
  (1014, 'Farid Haddad',      'active', '2023-12-01', NULL),
  (1015, 'Ngaio Parata',      'active', '2024-01-15', NULL),
  (1016, 'Peter Vasilakis',   'active', '2024-02-03', NULL),
  (1017, 'Odette Marchand',    'active', '2024-02-27', NULL),
  (1018, 'Kwame Asante',      'active', '2024-03-18', NULL),
  (1019, 'Eleanor Price',     'closed', '2024-04-09', '2026-02-14'),
  (1020, 'Rafael Costa',      'active', '2024-05-02', NULL),
  (1021, 'Mei Lin Wong',      'active', '2024-05-29', NULL),
  (1022, 'Callum Fraser',     'active', '2024-06-20', NULL),
  (1023, 'Anika Sharma',      'active', '2024-07-11', NULL),
  (1024, 'Declan Byrne',      'active', '2024-08-01', NULL),
  (1025, 'Ruth Abebe',        'active', '2024-08-26', NULL),
  (1026, 'Jonah Fielding',    'closed', '2024-09-13', '2026-07-15'),
  (1027, 'Sienna Moretti',    'active', '2024-10-07', NULL),
  (1028, 'Hiroshi Mori',      'active', '2024-10-30', NULL),
  (1029, 'Talia Rosen',       'active', '2024-11-21', NULL),
  (1030, 'Ben Kapoor',        'active', '2024-12-09', NULL),
  (1031, 'Matilda Grant',     'active', '2025-01-17', NULL),
  (1032, 'Ivan Petrov',       'active', '2025-02-05', NULL),
  (1033, 'Leila Nasser',      'closed', '2025-03-01', '2026-03-09'),
  (1034, 'George Whitfield',  'active', '2025-03-24', NULL),
  (1035, 'Amara Eze',         'active', '2025-04-16', NULL),
  (1036, 'Finn Gallagher',    'active', '2025-05-08', NULL),
  (1037, 'Priyanka Rao',      'active', '2025-06-02', NULL),
  (1038, 'Tom Hennessy',      'closed', '2025-06-25', '2026-08-19'),
  (1039, 'Zoe Papadopoulos',  'active', '2025-07-19', NULL),
  (1040, 'Liam Duong',        'active', '2025-08-13', NULL),
  (1041, 'Grace Mwangi',      'active', '2025-09-05', NULL),
  (1042, 'Henry Ashworth',    'active', '2025-10-01', NULL),
  (1043, 'Aroha Williams',    'active', '2025-11-12', NULL),
  (1044, 'Nikhil Joshi',      'active', '2026-01-08', NULL),
  (1045, 'Clara Schmidt',     'closed', '2026-02-02', '2026-09-24'),
  (1046, 'Ezra Cohen',        'active', '2026-05-19', NULL),
  (1047, 'Paloma Reyes',      'active', '2026-07-27', NULL),
  (1048, 'Joel Ferreira',     'active', '2026-09-03', NULL);

-- The current customer list (replaced customers_v1 on 31 Mar 2026). A view over
-- billing, so it always agrees with the source.
CREATE VIEW customers AS
  SELECT customer_id, name, status, opened_on, closed_on FROM billing_accounts;

-- The deprecated table. The hardship letters job still refreshes names nightly, but
-- status has not been maintained since 31 Mar 2026: accounts closed after that
-- still say 'active'.
CREATE TABLE customers_v1 (
  customer_id    INTEGER PRIMARY KEY,
  name           TEXT NOT NULL,
  status         TEXT NOT NULL,
  last_refreshed TEXT NOT NULL   -- YYYY-MM-DD HH:MM
);

INSERT INTO customers_v1
  SELECT customer_id, name,
         CASE WHEN closed_on > '2026-03-31' THEN 'active' ELSE status END,
         '2026-10-12 01:00'
  FROM billing_accounts;

-- Addresses: one supply address per customer, and since 1 Jul 2026 a postal
-- address for customers who get paper bills somewhere else.
CREATE TABLE addresses (
  address_id   INTEGER PRIMARY KEY,
  customer_id  INTEGER NOT NULL REFERENCES billing_accounts (customer_id),
  address_type TEXT NOT NULL,   -- supply or postal
  suburb       TEXT NOT NULL,
  region       TEXT NOT NULL,
  added_on     TEXT NOT NULL
);

INSERT INTO addresses (customer_id, address_type, suburb, region, added_on) VALUES
  (1001, 'supply', 'Maitland', 'Hunter', '2023-02-11'),
  (1002, 'supply', 'Gosford', 'Central Coast', '2023-03-02'),
  (1003, 'supply', 'Wollongong', 'Illawarra', '2023-03-19'),
  (1004, 'supply', 'Katoomba', 'Blue Mountains', '2023-04-05'),
  (1005, 'supply', 'Cessnock', 'Hunter', '2023-05-14'),
  (1006, 'supply', 'Wyong', 'Central Coast', '2023-06-01'),
  (1007, 'supply', 'Kiama', 'Illawarra', '2023-06-23'),
  (1008, 'supply', 'Singleton', 'Hunter', '2023-07-08'),
  (1009, 'supply', 'Leura', 'Blue Mountains', '2023-08-17'),
  (1010, 'supply', 'Terrigal', 'Central Coast', '2023-09-04'),
  (1011, 'supply', 'Shellharbour', 'Illawarra', '2023-09-30'),
  (1012, 'supply', 'Newcastle', 'Hunter', '2023-10-12'),
  (1013, 'supply', 'Woy Woy', 'Central Coast', '2023-11-06'),
  (1014, 'supply', 'Thirroul', 'Illawarra', '2023-12-01'),
  (1015, 'supply', 'Springwood', 'Blue Mountains', '2024-01-15'),
  (1016, 'supply', 'Maitland', 'Hunter', '2024-02-03'),
  (1017, 'supply', 'Gosford', 'Central Coast', '2024-02-27'),
  (1018, 'supply', 'Wollongong', 'Illawarra', '2024-03-18'),
  (1019, 'supply', 'Cessnock', 'Hunter', '2024-04-09'),
  (1020, 'supply', 'Blackheath', 'Blue Mountains', '2024-05-02'),
  (1021, 'supply', 'Wyong', 'Central Coast', '2024-05-29'),
  (1022, 'supply', 'Kiama', 'Illawarra', '2024-06-20'),
  (1023, 'supply', 'Singleton', 'Hunter', '2024-07-11'),
  (1024, 'supply', 'Terrigal', 'Central Coast', '2024-08-01'),
  (1025, 'supply', 'Katoomba', 'Blue Mountains', '2024-08-26'),
  (1026, 'supply', 'Newcastle', 'Hunter', '2024-09-13'),
  (1027, 'supply', 'Shellharbour', 'Illawarra', '2024-10-07'),
  (1028, 'supply', 'Woy Woy', 'Central Coast', '2024-10-30'),
  (1029, 'supply', 'Maitland', 'Hunter', '2024-11-21'),
  (1030, 'supply', 'Thirroul', 'Illawarra', '2024-12-09'),
  (1031, 'supply', 'Leura', 'Blue Mountains', '2025-01-17'),
  (1032, 'supply', 'Gosford', 'Central Coast', '2025-02-05'),
  (1033, 'supply', 'Cessnock', 'Hunter', '2025-03-01'),
  (1034, 'supply', 'Wollongong', 'Illawarra', '2025-03-24'),
  (1035, 'supply', 'Singleton', 'Hunter', '2025-04-16'),
  (1036, 'supply', 'Wyong', 'Central Coast', '2025-05-08'),
  (1037, 'supply', 'Springwood', 'Blue Mountains', '2025-06-02'),
  (1038, 'supply', 'Kiama', 'Illawarra', '2025-06-25'),
  (1039, 'supply', 'Newcastle', 'Hunter', '2025-07-19'),
  (1040, 'supply', 'Terrigal', 'Central Coast', '2025-08-13'),
  (1041, 'supply', 'Shellharbour', 'Illawarra', '2025-09-05'),
  (1042, 'supply', 'Maitland', 'Hunter', '2025-10-01'),
  (1043, 'supply', 'Blackheath', 'Blue Mountains', '2025-11-12'),
  (1044, 'supply', 'Woy Woy', 'Central Coast', '2026-01-08'),
  (1045, 'supply', 'Thirroul', 'Illawarra', '2026-02-02'),
  (1046, 'supply', 'Cessnock', 'Hunter', '2026-05-19'),
  (1047, 'supply', 'Katoomba', 'Blue Mountains', '2026-07-27'),
  (1048, 'supply', 'Gosford', 'Central Coast', '2026-09-03'),
  -- postal addresses, from 1 Jul 2026 (paper bills sent somewhere else)
  (1002, 'postal', 'Gosford', 'Central Coast', '2026-07-01'),
  (1004, 'postal', 'Penrith', 'Sydney', '2026-07-01'),
  (1005, 'postal', 'Cessnock', 'Hunter', '2026-07-01'),
  (1009, 'postal', 'Leura', 'Blue Mountains', '2026-07-01'),
  (1011, 'postal', 'Wollongong', 'Illawarra', '2026-07-01'),
  (1012, 'postal', 'Newcastle', 'Hunter', '2026-07-01'),
  (1015, 'postal', 'Parramatta', 'Sydney', '2026-07-01'),
  (1018, 'postal', 'Wollongong', 'Illawarra', '2026-07-01'),
  (1021, 'postal', 'Wyong', 'Central Coast', '2026-07-01'),
  (1024, 'postal', 'Gosford', 'Central Coast', '2026-07-01'),
  (1026, 'postal', 'Maitland', 'Hunter', '2026-07-01'),
  (1029, 'postal', 'Maitland', 'Hunter', '2026-07-01'),
  (1031, 'postal', 'Katoomba', 'Blue Mountains', '2026-08-04'),
  (1036, 'postal', 'Gosford', 'Central Coast', '2026-08-21'),
  (1040, 'postal', 'Chatswood', 'Sydney', '2026-09-02'),
  (1043, 'postal', 'Katoomba', 'Blue Mountains', '2026-09-15'),
  (1045, 'postal', 'Kiama', 'Illawarra', '2026-09-22'),
  (1047, 'postal', 'Springwood', 'Blue Mountains', '2026-09-28');

-- The board pack's feed. Written in 2025, when addresses held one row per customer.
CREATE VIEW board_pack_customers AS
  SELECT c.customer_id, c.name, a.region
  FROM customers_v1 c
  JOIN addresses a ON a.customer_id = c.customer_id
  WHERE c.status = 'active';

-- The catalogue: what each object is, its status and who looks after it.
CREATE TABLE catalog_objects (
  name           TEXT PRIMARY KEY,
  kind           TEXT NOT NULL,   -- table, view, job or report
  status         TEXT NOT NULL,   -- current or deprecated
  steward_role   TEXT NOT NULL,
  description    TEXT NOT NULL,
  replaced_by    TEXT,
  deprecated_on  TEXT,
  last_refreshed TEXT
);

INSERT INTO catalog_objects VALUES
  ('billing_accounts', 'table', 'current', 'Billing systems analyst',
   'Billing system extract: one row per billing account.', NULL, NULL, '2026-10-12 01:00'),
  ('customers', 'view', 'current', 'Data engineer',
   'The current customer list: one row per customer. Use this one.', NULL, NULL, '2026-10-12 01:00'),
  ('customers_v1', 'table', 'deprecated', 'Data engineer',
   'Old customer list. Deprecated 31 Mar 2026: use customers. Still refreshed for the hardship letters job.',
   'customers', '2026-03-31', '2026-10-12 01:00'),
  ('addresses', 'table', 'current', 'Billing systems analyst',
   'Customer addresses. See address_type.', NULL, NULL, '2026-10-12 01:00'),
  ('board_pack_customers', 'view', 'current', 'Reporting analyst',
   'Feed for the board pack''s Active customers slide.', NULL, NULL, '2026-10-12 01:00'),
  ('board_pack_slide', 'report', 'current', 'Finance reporting lead',
   'Board pack, slide 4: Active customers by region.', NULL, NULL, '2026-10-09 16:00'),
  ('hardship_letters_job', 'job', 'current', 'Customer operations lead',
   'Monthly hardship letters mail merge.', NULL, NULL, '2026-10-01 06:00');

-- Lineage: each row says "upstream feeds downstream".
CREATE TABLE lineage_edges (
  upstream   TEXT NOT NULL,
  downstream TEXT NOT NULL
);

INSERT INTO lineage_edges VALUES
  ('billing_accounts', 'customers'),
  ('billing_accounts', 'customers_v1'),
  ('customers_v1', 'hardship_letters_job'),
  ('customers_v1', 'board_pack_customers'),
  ('addresses', 'board_pack_customers'),
  ('board_pack_customers', 'board_pack_slide');

-- Comments on catalogue pages.
CREATE TABLE catalog_comments (
  comment_id  INTEGER PRIMARY KEY,
  object_name TEXT NOT NULL,
  posted_at   TEXT NOT NULL,
  author_role TEXT NOT NULL,
  body        TEXT NOT NULL,
  replies     INTEGER NOT NULL
);

INSERT INTO catalog_comments VALUES
  (1, 'customers_v1', '2026-03-31 16:05', 'Data engineer',
   'Deprecated: please move to customers. This table keeps refreshing for the hardship letters job until that job moves.', 2),
  (2, 'addresses', '2026-07-01 09:30', 'Billing systems analyst',
   'addresses now holds postal addresses too. Filter on address_type = ''supply'' for one row per customer.', 0),
  (3, 'customers_v1', '2026-09-18 10:42', 'Junior analyst, Finance',
   'Is customers_v1 still OK for the board pack? It says deprecated, and the pack''s total looks a lot higher than billing''s. Happy to be told I''m wrong!', 0);

-- Monitors (data quality checks) and where their alerts go.
CREATE TABLE monitors (
  monitor_id     INTEGER PRIMARY KEY,
  name           TEXT NOT NULL,
  target         TEXT NOT NULL,
  rule           TEXT NOT NULL,
  schedule       TEXT NOT NULL,
  notify_to      TEXT NOT NULL,
  created_on     TEXT NOT NULL,
  routed_by_role TEXT NOT NULL,
  last_passed_on TEXT NOT NULL
);

INSERT INTO monitors VALUES
  (1, 'bp_feed_one_row_per_customer', 'board_pack_customers', 'each customer_id appears once',
   'nightly 02:00', 'crm-migration@bellbird.example', '2026-02-10', 'CRM migration project manager', '2026-07-01'),
  (2, 'billing_accounts_fresh', 'billing_accounts', 'refreshed in the last 26 hours',
   'nightly 02:00', 'data-alerts@bellbird.example', '2025-11-03', 'Data engineer', '2026-10-12');

-- The monitor log keeps the last 30 nights. observed: for monitor 1, how many
-- customer_ids appear more than once; for monitor 2, hours since the refresh.
CREATE TABLE monitor_runs (
  run_id     INTEGER PRIMARY KEY,
  monitor_id INTEGER NOT NULL REFERENCES monitors (monitor_id),
  run_at     TEXT NOT NULL,
  result     TEXT NOT NULL,   -- pass or fail
  observed   INTEGER NOT NULL
);

WITH RECURSIVE nights(d) AS (
  SELECT '2026-09-13'
  UNION ALL
  SELECT date(d, '+1 day') FROM nights WHERE d < '2026-10-12'
)
INSERT INTO monitor_runs (monitor_id, run_at, result, observed)
  SELECT 1, d || ' 02:00', 'fail',
         (SELECT COUNT(*) FROM addresses a JOIN customers_v1 v ON v.customer_id = a.customer_id
          WHERE a.address_type = 'postal' AND v.status = 'active' AND a.added_on < d)
  FROM nights
  UNION ALL
  SELECT 2, d || ' 02:00', 'pass', 1 FROM nights
  ORDER BY 2, 1;

-- Mailboxes that alerts can go to.
CREATE TABLE mailboxes (
  address     TEXT PRIMARY KEY,
  purpose     TEXT NOT NULL,
  status      TEXT NOT NULL,   -- monitored or no owner
  last_opened TEXT NOT NULL,
  readers     INTEGER NOT NULL
);

INSERT INTO mailboxes VALUES
  ('data-alerts@bellbird.example', 'Data platform alerts (on-call roster)', 'monitored', '2026-10-12', 3),
  ('crm-migration@bellbird.example', 'CRM migration project (closed 30 Apr 2026)', 'no owner', '2026-05-14', 0),
  ('finance-bi@bellbird.example', 'Finance reporting team', 'monitored', '2026-10-12', 4),
  ('board-papers@bellbird.example', 'Board secretariat', 'monitored', '2026-10-09', 2);

-- Change notices, and who is subscribed to each object's notices.
CREATE TABLE change_notices (
  notice_id   INTEGER PRIMARY KEY,
  object_name TEXT NOT NULL,
  sent_on     TEXT NOT NULL,
  summary     TEXT NOT NULL
);

INSERT INTO change_notices VALUES
  (1, 'customers_v1', '2026-03-31', 'Deprecated: use customers. Still refreshed for the hardship letters job; status is no longer maintained.'),
  (2, 'addresses', '2026-07-01', 'Now holds postal addresses as well as supply addresses. New column: address_type.');

CREATE TABLE subscriptions (
  object_name     TEXT NOT NULL,
  subscriber_role TEXT NOT NULL
);

INSERT INTO subscriptions VALUES
  ('customers_v1', 'Data engineer'),
  ('customers_v1', 'Customer operations lead'),
  ('addresses', 'Data engineer'),
  ('addresses', 'Billing systems analyst');
