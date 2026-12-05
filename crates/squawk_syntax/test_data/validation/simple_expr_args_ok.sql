select xmlexists('/a' passing ('<a/>'::xml));

select xmlexists('/a' passing xml '<a/>' by ref);

select xmlexists('/a' passing t.x) from t;

select * from xmltable('/a' passing (xml '<a/>' || '') columns x int path 'x');

select json_object('a' || 'b' : 1, ('a'::text) value 1, 'a' value 1, cast('a' as text) value 2);

select json_objectagg((k::text) value v) from t;
