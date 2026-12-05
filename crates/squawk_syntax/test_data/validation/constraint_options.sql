create table t (a int primary key not valid);

create table t (a int, b int, unique (a) not valid);

alter table t add constraint c unique (a) not valid;

create table t (a int unique not enforced);

create table t (a int, unique (a) not enforced);

create table t (a int not null not enforced);

create table t (a int check (a > 0) deferrable);

create table t (a int not null deferrable);

create table t (a int not null not deferrable);

create table t (a int, check (a > 0) initially deferred);

alter table t add constraint c check (a > 0) deferrable;

create domain d as int check (value > 0) not valid;

create domain d as int not null not valid;

create domain d as int check (value > 0) deferrable;

alter domain d add constraint c check (value > 0) deferrable;

create table t (a int, primary key (a) enforced);

create table t (a int, unique (a) enforced);

create table t (a int, exclude (a with =) no inherit);

alter table t alter constraint c deferrable inherit;

alter table t alter constraint c inherit not enforced;
