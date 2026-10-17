-- How did the load job's runs end this week?
SELECT status, COUNT(*)
FROM pipeline_runs
GROUP BY status;
