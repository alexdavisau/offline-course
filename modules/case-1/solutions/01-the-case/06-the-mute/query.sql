-- What happened to each alert after the rule fired?
SELECT outcome, COUNT(*)
FROM alert_events
GROUP BY outcome;
