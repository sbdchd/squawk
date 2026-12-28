create table t (a text collate "C" collate "POSIX");

alter table t add column b text collate "C" not null collate "POSIX";
