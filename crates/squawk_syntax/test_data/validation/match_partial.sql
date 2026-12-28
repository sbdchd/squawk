create table t (a int references r match partial);

alter table t add foreign key (a, b) references t1 match partial;
