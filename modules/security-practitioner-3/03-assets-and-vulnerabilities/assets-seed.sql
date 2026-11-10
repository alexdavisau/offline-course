-- Larkspur Freight's asset inventory and vulnerability findings.
-- Today is fixed in the one-row today table, so answers never age.

CREATE TABLE today (day TEXT);
INSERT INTO today VALUES ('2026-11-03');

-- left_on: the person's last day; NULL while they still work here.
CREATE TABLE staff (
  id INTEGER PRIMARY KEY,
  name TEXT,
  left_on TEXT
);
INSERT INTO staff VALUES
  (1, 'Margaret Osei', NULL),
  (2, 'Tom Ellery', NULL),
  (3, 'Nadia Kovac', NULL),
  (4, 'Kenji Mori', NULL),
  (5, 'Lucia Ferraro', NULL),
  (6, 'Joy Adeyemi', NULL),
  (7, 'Ben Tasker', NULL),
  (8, 'Sam Whitlock', NULL),
  (9, 'Ana Lima', NULL),
  (10, 'Hugo Brandt', NULL),
  (11, 'Rosa Delgado', NULL),
  (12, 'Michael Tang', '2026-09-18'),
  (13, 'Jo Dean', '2026-10-30'),
  (14, 'Priya Walsh', '2026-01-09'),
  (15, 'Hannah Grant', '2025-12-12'),
  (16, 'Owen Price', '2025-10-24');

-- assigned_to: who has the device (NULL: nobody, as for a server
-- or a spare); returned_on: the day they handed it back (NULL: they
-- still have it); internet_facing: 1 yes, 0 no, NULL not checked yet;
-- owner_id: who answers for the asset (NULL: nobody recorded).
CREATE TABLE assets (
  tag TEXT PRIMARY KEY,
  model TEXT,
  kind TEXT,
  assigned_to INTEGER,
  returned_on TEXT,
  internet_facing INTEGER,
  owner_id INTEGER
);
INSERT INTO assets VALUES
  ('LT-0110', '15-inch workstation', 'laptop', 11, NULL, 0, 2),
  ('LT-0109', '13-inch light', 'laptop', 3, NULL, 0, 2),
  ('LT-0108', '13-inch light', 'laptop', 12, '2026-09-21', 0, 2),
  ('LT-0107', '14-inch standard', 'laptop', NULL, NULL, 0, 2),
  ('LT-0106', '13-inch light', 'laptop', 15, '2025-12-11', 0, 2),
  ('LT-0105', '14-inch standard', 'laptop', 14, NULL, 0, 2),
  ('LT-0104', '15-inch workstation', 'laptop', 16, '2025-10-27', 0, 2),
  ('LT-0103', '13-inch light', 'laptop', 13, '2026-10-30', 0, 2),
  ('LT-0102', '14-inch standard', 'laptop', 9, NULL, 0, 2),
  ('LT-0101', '14-inch standard', 'laptop', 8, NULL, 0, 2),
  ('PH-0301', 'standard phone', 'phone', 14, NULL, 0, 2),
  ('HS-0207', 'rugged handheld', 'scanner', 12, '2026-09-25', 0, 7),
  ('WEB-TRK-01', 'rack server', 'server', NULL, NULL, 1, 9),
  ('BKG-01', 'cloud server', 'server', NULL, NULL, 1, 8),
  ('BKG-02', 'cloud server', 'server', NULL, NULL, 1, 8),
  ('BKG-03', 'cloud server', 'server', NULL, NULL, 1, 8),
  ('FS-01', 'rack server', 'server', NULL, NULL, 0, 2),
  ('JUMP-01', 'small server', 'server', NULL, NULL, 0, 8),
  ('COLD-BNE-1', 'controller unit', 'controller', NULL, NULL, 0, 3),
  ('FIRE-GEE-1', 'panel unit', 'fire panel', NULL, NULL, 0, 3),
  ('PRN-GEE-2', 'label printer', 'printer', NULL, NULL, 0, NULL),
  ('TEST-08', 'small server', 'server', NULL, NULL, NULL, 8);

-- severity follows the CVSS bands: low 0.1-3.9, medium 4.0-6.9,
-- high 7.0-8.9, critical 9.0-10.0.
CREATE TABLE findings (
  id INTEGER PRIMARY KEY,
  asset_tag TEXT,
  cvss REAL,
  severity TEXT,
  found_on TEXT,
  status TEXT
);
INSERT INTO findings VALUES
  (101, 'WEB-TRK-01', 9.8, 'critical', '2026-10-30', 'open'),
  (102, 'BKG-01', 8.1, 'high', '2026-10-08', 'open'),
  (103, 'BKG-02', 8.1, 'high', '2026-09-22', 'open'),
  (104, 'WEB-TRK-01', 7.0, 'high', '2026-10-10', 'open'),
  (105, 'BKG-03', 9.1, 'critical', '2026-10-20', 'closed'),
  (106, 'FS-01', 9.4, 'critical', '2026-10-27', 'open'),
  (107, 'WEB-TRK-01', 6.9, 'medium', '2026-08-01', 'open'),
  (108, 'BKG-01', 5.3, 'medium', '2026-08-12', 'open'),
  (109, 'BKG-02', 4.3, 'medium', '2026-08-13', 'open'),
  (110, 'COLD-BNE-1', 7.5, 'high', '2026-10-05', 'open'),
  (111, 'PRN-GEE-2', 8.8, 'high', '2026-09-30', 'open'),
  (112, 'JUMP-01', 3.1, 'low', '2026-05-01', 'open'),
  (113, 'WEB-TRK-01', 5.0, 'medium', '2026-10-28', 'open'),
  (114, 'BKG-03', 9.0, 'critical', '2026-10-30', 'open'),
  (115, 'WEB-TRK-01', 7.8, 'high', '2026-09-01', 'closed'),
  (116, 'COLD-BNE-1', 9.6, 'critical', '2026-10-29', 'open'),
  (117, 'LT-0102', 6.5, 'medium', '2026-10-14', 'open'),
  (118, 'BKG-02', 2.7, 'low', '2026-07-20', 'open'),
  (119, 'TEST-08', 8.6, 'high', '2026-10-31', 'open'),
  (120, 'BKG-01', 9.0, 'critical', '2026-10-30', 'closed'),
  (121, 'BKG-02', 9.0, 'critical', '2026-10-30', 'closed');
