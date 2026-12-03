select xmlexists('/a' passing '<a/>'::xml);

select xmlexists('/a' passing by ref '<a/>'::xml);

select * from xmltable('/a' passing '<a/>'::xml columns x int path 'x');

select * from xmltable('/a' passing xml '<a/>' || '' columns x int path 'x');

select json_object('a' || 'b' value 1);

select json_object(key 'a'::text value 1);

select json_objectagg(k::text value v) from t;
