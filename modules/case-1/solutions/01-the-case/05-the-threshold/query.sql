-- How many give-ups happened up to the first alert?
SELECT COUNT(*)
FROM pipeline_runs
WHERE status = 'gave_up'
  AND started_at <= '2026-10-21 22:00';
