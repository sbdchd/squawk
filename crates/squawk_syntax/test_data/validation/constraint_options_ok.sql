create table t1 (a int references p deferrable initially deferred not enforced);

create table t3 (a int not null no inherit);

create table t4 (a int unique not deferrable initially immediate);

create table t5 (a int, check (a > 0) not deferrable initially immediate);

create table t6 (a int check (a > 0) enforced, b int check (b > 0) no inherit);

create table t8 (a int, b int, primary key (a) deferrable, unique (b) initially deferred deferrable, exclude (a with =) deferrable);

create domain d as int check (value > 0) not null;

alter domain d add constraint c4 check (value > 0) not deferrable;
