create table t1 (a int references p deferrable initially deferred not enforced);

create table t2 (a int, check (a > 0) not valid no inherit, check (a > 1) not enforced);

create table t3 (a int not null no inherit);

create table t4 (a int unique not deferrable initially immediate);

create table t5 (a int, check (a > 0) not deferrable initially immediate);

create table t6 (a int check (a > 0) enforced, b int check (b > 0) no inherit);

create table t7 (a int, foreign key (a) references p not valid not enforced deferrable);

create table t8 (a int, b int, primary key (a) deferrable, unique (b) initially deferred deferrable, exclude (a with =) deferrable);

alter table t9 add constraint c1 not null a not valid;

alter table t2 add constraint c2 check (a > 0) not valid;

alter table t9 alter constraint c1 inherit;

alter table t9 alter constraint c1 no inherit;

alter table t7 alter constraint c3 deferrable initially deferred;

create domain d as int check (value > 0) not null;

alter domain d add constraint c3 check (value > 0) not valid;

alter domain d add constraint c4 check (value > 0) not deferrable;
