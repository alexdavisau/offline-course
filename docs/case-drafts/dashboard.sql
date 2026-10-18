-- Case 1, "The dashboard that never blinked": Ironbark Parcels, a made-up Sydney
-- parcel carrier with four depots. Original data, for training only.
-- The story opens on Thursday 22 October 2026 at 14:45. The depot scanner system's
-- API has been down since just after midnight on Tuesday 20 October.
--
-- Planted anomalies (see Course_Plans/Cases_0-1.md):
-- 1. deliveries_load retries, then gives up, and logs it at INFO: 16 runs in a row.
-- 2. The tile shows the newest row in ontime_daily, with no date: Monday's 99%.
-- 3. The freshness check measures built_at (rebuilt hourly), not the data's own day.
-- 4. The give-up alert's threshold went from 1 to 12 in a row on 30 Sep.
-- 5. The one alert that was sent was muted for 72 hours as "flaky".
-- Witness: the graduate analyst's comment on the tile has no replies.

-- The depot system's own daily totals, sent by the depot vendor by email this
-- morning while the API is down. The truth. Thursday is up to 14:00.
CREATE TABLE depot_daily (
  depot      TEXT NOT NULL,
  day        TEXT NOT NULL,     -- YYYY-MM-DD
  deliveries INTEGER NOT NULL,
  on_time    INTEGER NOT NULL,
  as_of      TEXT NOT NULL
);

INSERT INTO depot_daily VALUES
  ('Botany',        '2026-10-15', 302, 299, '2026-10-15 23:59'),
  ('Eastern Creek', '2026-10-15', 288, 286, '2026-10-15 23:59'),
  ('Moorebank',     '2026-10-15', 275, 273, '2026-10-15 23:59'),
  ('Silverwater',   '2026-10-15', 298, 295, '2026-10-15 23:59'),
  ('Botany',        '2026-10-16', 320, 316, '2026-10-16 23:59'),
  ('Eastern Creek', '2026-10-16', 301, 297, '2026-10-16 23:59'),
  ('Moorebank',     '2026-10-16', 290, 288, '2026-10-16 23:59'),
  ('Silverwater',   '2026-10-16', 310, 306, '2026-10-16 23:59'),
  ('Botany',        '2026-10-19', 310, 307, '2026-10-19 23:59'),
  ('Eastern Creek', '2026-10-19', 295, 292, '2026-10-19 23:59'),
  ('Moorebank',     '2026-10-19', 280, 277, '2026-10-19 23:59'),
  ('Silverwater',   '2026-10-19', 305, 303, '2026-10-19 23:59'),
  ('Botany',        '2026-10-20', 298, 251, '2026-10-20 23:59'),
  ('Eastern Creek', '2026-10-20', 287, 236, '2026-10-20 23:59'),
  ('Moorebank',     '2026-10-20', 279, 230, '2026-10-20 23:59'),
  ('Silverwater',   '2026-10-20', 301, 262, '2026-10-20 23:59'),
  ('Botany',        '2026-10-21', 305, 214, '2026-10-21 23:59'),
  ('Eastern Creek', '2026-10-21', 290, 198, '2026-10-21 23:59'),
  ('Moorebank',     '2026-10-21', 284, 205, '2026-10-21 23:59'),
  ('Silverwater',   '2026-10-21', 296, 221, '2026-10-21 23:59'),
  ('Botany',        '2026-10-22', 190, 131, '2026-10-22 14:00'),
  ('Eastern Creek', '2026-10-22', 182, 120, '2026-10-22 14:00'),
  ('Moorebank',     '2026-10-22', 175, 119, '2026-10-22 14:00'),
  ('Silverwater',   '2026-10-22', 188, 136, '2026-10-22 14:00');

-- The warehouse copy, loaded by deliveries_load every 4 hours. Nothing since
-- Monday's last load.
CREATE TABLE wh_depot_daily (
  depot      TEXT NOT NULL,
  day        TEXT NOT NULL,
  deliveries INTEGER NOT NULL,
  on_time    INTEGER NOT NULL,
  loaded_at  TEXT NOT NULL
);

INSERT INTO wh_depot_daily
  SELECT depot, day, deliveries, on_time,
         CASE day WHEN '2026-10-19' THEN '2026-10-19 22:00' ELSE date(day, '+1 day') || ' 02:00' END
  FROM depot_daily WHERE day <= '2026-10-19';

-- The summary the dashboard reads. build_ontime_daily rebuilds every row on the
-- hour from wh_depot_daily, whether or not anything new has arrived.
CREATE TABLE ontime_daily (
  day        TEXT PRIMARY KEY,
  deliveries INTEGER NOT NULL,
  on_time    INTEGER NOT NULL,
  pct        REAL NOT NULL,     -- on-time %, one decimal place
  built_at   TEXT NOT NULL
);

INSERT INTO ontime_daily
  SELECT day, SUM(deliveries), SUM(on_time),
         ROUND(100.0 * SUM(on_time) / SUM(deliveries), 1), '2026-10-22 14:00'
  FROM wh_depot_daily GROUP BY day;

-- Dashboard tiles and the query behind each.
CREATE TABLE dashboard_tiles (
  tile         TEXT PRIMARY KEY,
  query        TEXT NOT NULL,
  shows_as_of  INTEGER NOT NULL,   -- 1 if the tile shows the data's date
  owner_role   TEXT NOT NULL,
  note         TEXT NOT NULL
);

INSERT INTO dashboard_tiles VALUES
  ('On-time deliveries today', 'SELECT pct FROM ontime_daily ORDER BY day DESC LIMIT 1', 0,
   'BI developer', 'Shows the last good value if today''s figure isn''t ready, so the tile is never blank.'),
  ('Deliveries today', 'SELECT deliveries FROM ontime_daily ORDER BY day DESC LIMIT 1', 0,
   'BI developer', 'Shows the last good value if today''s figure isn''t ready, so the tile is never blank.');

-- The load job's run log, every 4 hours from Monday 19 Oct.
CREATE TABLE pipeline_runs (
  run_id     INTEGER PRIMARY KEY,
  job        TEXT NOT NULL,
  started_at TEXT NOT NULL,
  status     TEXT NOT NULL,     -- success or gave_up
  attempts   INTEGER NOT NULL,
  log_level  TEXT NOT NULL,
  message    TEXT NOT NULL
);

WITH RECURSIVE slots(t) AS (
  SELECT '2026-10-19 02:00'
  UNION ALL
  SELECT strftime('%Y-%m-%d %H:%M', t, '+4 hours') FROM slots WHERE t < '2026-10-22 14:00'
)
INSERT INTO pipeline_runs (job, started_at, status, attempts, log_level, message)
  SELECT 'deliveries_load', t,
         CASE WHEN t <= '2026-10-19 22:00' THEN 'success' ELSE 'gave_up' END,
         CASE WHEN t <= '2026-10-19 22:00' THEN 1 ELSE 4 END,
         'INFO',
         CASE WHEN t <= '2026-10-19 22:00' THEN 'loaded depot totals'
              ELSE 'depot API not responding after 3 retries; will try again next run' END
  FROM slots;

-- The freshness check on the summary, 30 minutes after each load.
CREATE TABLE freshness_checks (
  check_id        INTEGER PRIMARY KEY,
  target          TEXT NOT NULL,
  measured_column TEXT NOT NULL,
  checked_at      TEXT NOT NULL,
  age_hours       REAL NOT NULL,
  threshold_hours REAL NOT NULL,
  result          TEXT NOT NULL
);

INSERT INTO freshness_checks (target, measured_column, checked_at, age_hours, threshold_hours, result)
  SELECT 'ontime_daily', 'built_at', strftime('%Y-%m-%d %H:%M', started_at, '+30 minutes'), 0.5, 6, 'pass'
  FROM pipeline_runs;

-- The give-up alert's settings over time.
CREATE TABLE alert_rule_history (
  rule                  TEXT NOT NULL,
  changed_on            TEXT NOT NULL,
  threshold_consecutive INTEGER NOT NULL,   -- give-ups in a row before it alerts
  changed_by_role       TEXT NOT NULL,
  reason                TEXT NOT NULL
);

INSERT INTO alert_rule_history VALUES
  ('deliveries_load_gave_up', '2026-06-01', 1, 'Data engineer', 'New rule: alert on any give-up.'),
  ('deliveries_load_gave_up', '2026-09-30', 12, 'On-call lead',
   '38 alerts in September, all cleared by the next run. Alert only after 12 in a row (2 days).');

-- Every time the rule fired, and what happened to the alert.
CREATE TABLE alert_events (
  event_id  INTEGER PRIMARY KEY,
  rule      TEXT NOT NULL,
  fired_at  TEXT NOT NULL,
  outcome   TEXT NOT NULL,   -- sent or suppressed
  routed_to TEXT NOT NULL
);

INSERT INTO alert_events (rule, fired_at, outcome, routed_to) VALUES
  ('deliveries_load_gave_up', '2026-10-21 22:00', 'sent', 'on-call pager'),
  ('deliveries_load_gave_up', '2026-10-22 02:00', 'suppressed', 'on-call pager'),
  ('deliveries_load_gave_up', '2026-10-22 06:00', 'suppressed', 'on-call pager'),
  ('deliveries_load_gave_up', '2026-10-22 10:00', 'suppressed', 'on-call pager'),
  ('deliveries_load_gave_up', '2026-10-22 14:00', 'suppressed', 'on-call pager');

CREATE TABLE mutes (
  mute_id       INTEGER PRIMARY KEY,
  rule          TEXT NOT NULL,
  muted_at      TEXT NOT NULL,
  muted_until   TEXT NOT NULL,
  muted_by_role TEXT NOT NULL,
  reason        TEXT NOT NULL
);

INSERT INTO mutes VALUES
  (1, 'deliveries_load_gave_up', '2026-09-12 03:10', '2026-09-13 03:10', 'On-call engineer',
   'Flaky: cleared itself again.'),
  (2, 'deliveries_load_gave_up', '2026-10-21 22:15', '2026-10-24 22:15', 'On-call engineer',
   'Flaky: this rule fired 38 times last month and every one cleared itself.');

-- The catalogue core, as in every case.
CREATE TABLE catalog_objects (
  name         TEXT PRIMARY KEY,
  kind         TEXT NOT NULL,   -- table, job, check or tile
  status       TEXT NOT NULL,
  steward_role TEXT NOT NULL,
  description  TEXT NOT NULL,
  schedule     TEXT
);

INSERT INTO catalog_objects VALUES
  ('depot_api', 'source', 'current', 'Depot systems vendor', 'Depot scanner system: deliveries and on-time scans.', NULL),
  ('deliveries_load', 'job', 'current', 'Data engineer', 'Copies depot daily totals into the warehouse.', 'every 4 hours from 02:00'),
  ('wh_depot_daily', 'table', 'current', 'Data engineer', 'Warehouse copy of depot daily totals.', NULL),
  ('build_ontime_daily', 'job', 'current', 'Analytics engineer', 'Rebuilds ontime_daily from wh_depot_daily.', 'hourly'),
  ('ontime_daily', 'table', 'current', 'Analytics engineer', 'On-time % per day, all depots.', NULL),
  ('On-time deliveries today', 'tile', 'current', 'BI developer', 'Operations dashboard, top-left tile.', NULL);

CREATE TABLE lineage_edges (
  upstream   TEXT NOT NULL,
  downstream TEXT NOT NULL
);

INSERT INTO lineage_edges VALUES
  ('depot_api', 'deliveries_load'),
  ('deliveries_load', 'wh_depot_daily'),
  ('wh_depot_daily', 'build_ontime_daily'),
  ('build_ontime_daily', 'ontime_daily'),
  ('ontime_daily', 'On-time deliveries today');

CREATE TABLE catalog_comments (
  comment_id  INTEGER PRIMARY KEY,
  object_name TEXT NOT NULL,
  posted_at   TEXT NOT NULL,
  author_role TEXT NOT NULL,
  body        TEXT NOT NULL,
  replies     INTEGER NOT NULL
);

INSERT INTO catalog_comments VALUES
  (1, 'On-time deliveries today', '2026-09-02 09:15', 'Operations manager',
   'Can we drop the "as at" timestamp? It clutters the tile on the big screen.', 1),
  (2, 'On-time deliveries today', '2026-10-21 11:20', 'Graduate analyst, Customer service',
   'Customer service took about 140 late-parcel calls yesterday, but this tile still says 99%. Is it live?', 0);
