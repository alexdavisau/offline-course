-- Larkspur Freight's accounts, their owners and their access reviews.
-- Today is fixed in the one-row today table, so answers never age.

CREATE TABLE today (day TEXT);
INSERT INTO today VALUES ('2026-11-03');

-- left_on: the person's last day, past or already set for a coming
-- date; NULL when no last day is set. Someone has left once their
-- last day is before today: on their last day they still work here.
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
  (16, 'Owen Price', '2025-10-24'),
  (23, 'Leo Farrell', '2026-10-30'),
  (41, 'Ivy Marsh', '2026-11-02'),
  (57, 'Grace Sutton', NULL),
  (64, 'Luca Quill', '2026-10-02'),
  (88, 'Ravi Kaur', '2026-11-13'),
  (112, 'Elsa Lindqvist', NULL),
  (130, 'Tomas Nakamura', '2026-11-03');

-- owner_id: the staff id of the person who answers for the account
-- (NULL: nobody recorded). privileged: 1 for an admin account, which
-- is the only thing that makes an account privileged. active: 1 when
-- it can sign in, 0 when disabled. jit: 1 when its admin rights are
-- granted just in time for an approved change, then removed; 0 when
-- they're standing (always on). Only privileged accounts have jit 1.
CREATE TABLE accounts (
  name TEXT PRIMARY KEY,
  owner_id INTEGER,
  privileged INTEGER NOT NULL,
  active INTEGER NOT NULL,
  jit INTEGER NOT NULL,
  CHECK (jit = 0 OR privileged = 1)
);
INSERT INTO accounts VALUES
  ('vendor-scan', NULL, 1, 1, 0),
  ('mosei', 1, 0, 1, 0),
  ('tellery', 2, 0, 1, 0),
  ('svc-scan-old', 16, 0, 1, 0),
  ('nkovac', 3, 0, 1, 0),
  ('admnkovac', 3, 1, 1, 0),
  ('kmori', 4, 0, 1, 0),
  ('admkmori', 4, 1, 1, 1),
  ('lferraro', 5, 0, 1, 0),
  ('jadeyemi', 6, 0, 1, 0),
  ('svc-chatbot', NULL, 0, 1, 0),
  ('btasker', 7, 0, 1, 0),
  ('admbtasker', 7, 1, 1, 1),
  ('swhitlock', 8, 0, 1, 0),
  ('admswhitlock', 8, 1, 1, 1),
  ('svc-backup', 8, 1, 1, 0),
  ('alima', 9, 0, 1, 0),
  ('admalima', 9, 1, 1, 0),
  ('svc-reports', 9, 0, 1, 0),
  ('hbrandt', 10, 0, 1, 0),
  ('admhbrandt', 10, 1, 1, 1),
  ('rdelgado', 11, 0, 1, 0),
  ('mtang', 12, 0, 0, 0),
  ('admmtang', 12, 1, 1, 0),
  ('jdean', 13, 0, 1, 0),
  ('pwalsh', 14, 0, 0, 0),
  ('hgrant', 15, 0, 0, 0),
  ('lfarrell', 23, 0, 0, 0),
  ('imarsh', 41, 0, 1, 0),
  ('gsutton', 57, 0, 1, 0),
  ('lquill', 64, 0, 1, 0),
  ('rkaur', 88, 0, 1, 0),
  ('elindqvist', 112, 0, 1, 0),
  ('pmoreau', 123, 0, 1, 0),
  ('tnakamura', 130, 0, 1, 0),
  ('svc-reports-old', NULL, 0, 0, 0);

-- One row per access review: the account, and the day its owner's
-- manager confirmed it was still needed. An account can have many.
CREATE TABLE reviews (
  account TEXT,
  reviewed_on TEXT
);
INSERT INTO reviews VALUES
  ('admswhitlock', '2026-05-12'),
  ('admswhitlock', '2026-10-14'),
  ('admnkovac', '2026-04-07'),
  ('admnkovac', '2026-09-02'),
  ('admnkovac', '2026-10-01'),
  ('admkmori', '2026-02-10'),
  ('admkmori', '2026-08-04'),
  ('admbtasker', '2026-08-05'),
  ('admalima', '2026-03-02'),
  ('svc-backup', '2026-09-30'),
  ('admmtang', '2026-06-15'),
  ('svc-reports', '2026-10-20'),
  ('pwalsh', '2025-11-20');
