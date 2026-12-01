-- missing comma
create index i on t (a nulls first b nulls first);

create index i on t (f1 desc, nulls first, f4);
