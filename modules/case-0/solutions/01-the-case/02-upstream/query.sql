-- What feeds this object, and what state is each feeder in?
SELECT e.upstream, o.status
FROM lineage_edges e
JOIN catalog_objects o ON o.name = e.upstream
WHERE e.downstream = 'board_pack_customers';
