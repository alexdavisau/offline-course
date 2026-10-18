-- Where does each monitor send its alerts, and is anyone reading them?
SELECT m.notify_to, b.status, b.last_opened, COUNT(r.run_id)
FROM monitors m
JOIN mailboxes b ON b.address = m.notify_to
JOIN monitor_runs r ON r.monitor_id = m.monitor_id
WHERE r.result = 'fail'
GROUP BY m.notify_to, b.status, b.last_opened;
