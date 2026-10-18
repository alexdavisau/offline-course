-- When was ontime_daily last rebuilt?
SELECT MAX(built_at), MAX(day)
FROM ontime_daily;
