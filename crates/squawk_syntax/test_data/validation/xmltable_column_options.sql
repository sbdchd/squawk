select * from xmltable('/a' passing '<a/>' columns x int default 1 default 2);
