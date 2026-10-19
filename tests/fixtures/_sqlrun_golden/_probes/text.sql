SELECT 'a'||char(9)||'b' AS t, 'l1'||char(10)||'l2' AS nl, 'élan' AS u, '日本語' AS w, 'éx' AS comb;
SELECT 'x  ' AS a, 'y  ' AS b;
SELECT char(1)||'z' AS c, 'r'||char(13)||'s' AS d, x'41420043' AS e, 'p' AS f;
SELECT 'l1'||char(10)||'longer line two' AS a, 5 AS b;
SELECT 'ééé' AS c, '😀😀' AS emoji, 'a'||char(127)||'b' AS del, '𠀀！　' AS wide, 1 AS d;
SELECT 'x'||char(9)||'y'||char(9)||'z' AS t, 'ab'||char(10)||'c'||char(9)||'d' AS u, 1 AS d;
