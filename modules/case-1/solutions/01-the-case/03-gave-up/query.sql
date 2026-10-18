-- How did the load job's runs end this week?
SELECT status, log_level, COUNT(*)
FROM pipeline_runs
GROUP BY status, log_level;
