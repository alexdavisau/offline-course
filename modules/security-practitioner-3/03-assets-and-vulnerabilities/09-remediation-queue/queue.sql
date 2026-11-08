-- The weekly remediation queue: one query, written below.
-- Columns: id, owner, severity, days_left.
-- Tables: today(day), staff(id, name, left_on),
--   assets(tag, model, kind, assigned_to, returned_on,
--          internet_facing, owner_id),
--   findings(id, asset_tag, cvss, severity, found_on, status).

