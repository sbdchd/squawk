create table t (
  x int,
  description
  --          ^^^^ missing type
);
create table t (a int unique not deferrable initially deferred);

create table t (a int check (a > 0) enforced not enforced);

create table t (a int null no inherit);
