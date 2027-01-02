create table t of c inherits (x);

create table t partition of p for values in (1) inherits (x);
