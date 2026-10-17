-- How many give-ups happened up to the first alert?
SELECT COUNT(*)
FROM pipeline_runs
WHERE status = 'gave_up'
  AND started_at <= 'YYYY-MM-DD HH:MM';
