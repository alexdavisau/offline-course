-- Alignment, NULL, reals, blobs, empty sets, several statements on a line.
CREATE TABLE t(a,b);
INSERT INTO t VALUES(1,'café'),(22.5,NULL),(-3,'x'),(0.1,1e21),(1.0,x'00ff');
SELECT a, b AS bee FROM t;

SELECT 1 AS n; SELECT 'zz' AS long_header_name
;
SELECT * FROM t WHERE 0;
SELECT 1 AS x, 'ab' AS y UNION ALL SELECT 'abcdef', 12345678 UNION ALL SELECT NULL, 2.5;
SELECT printf('%.2f', 3.14159) AS p, '42' AS s, 7 AS i, 1.5e300*1e10 AS inf, -0.0 AS nz, 100.0 AS h, 2e-7 AS small;
SELECT '7' AS sss, 7 AS iii, x'37' AS bbb, 7.5 AS rrr, NULL AS nnn;
SELECT 123456 AS h, 'x' AS hh;
SELECT '' AS e, 1 AS f;
