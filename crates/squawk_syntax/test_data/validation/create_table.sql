create table t (
  x int,
  description
  --          ^^^^ missing type
);

create table t (b1 bool default 1 in (1, 2));

create table t (a int unique not deferrable initially deferred);

create table t (a int check (a > 0) enforced not enforced);

create table t (a int null no inherit);
