-- Who received the change notices?
SELECT n.object_name, n.sent_on, s.subscriber_role
FROM change_notices n
JOIN subscriptions s ON s.object_name = n.object_name
WHERE n.object_name IN ('customers_v1', 'addresses');
