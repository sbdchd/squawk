-- with missing table name
create table (
  sensor_id INTEGER
);

-- missing type
create table t (a);

-- trailing comma
create table t (a text,);

-- missing columns / constraints
create table t (,,,,,);

-- missing inherit
create table t ( c int check (c > 10) no;

-- a column list with SET DEFAULT is only supported for ON DELETE actions
create table t (
  a int,
  b int references bar on update cascade,
  c int references bar on update set null,
  d int references bar on update set default,
  e int references bar on update set default (a, b, c)
);

-- conflicting options
create unlogged table t (
  a int generated always as identity,
  b int generated always as identity (
    as bigint
    cache 100
    increment by 10
    increment 10
    sequence name foo
    restart with 500
    logged
    unlogged
    start with 10
    start 25
    owned by none
    owned by fooo.bar
    maxvalue 70
    minvalue 150
    no minvalue
    no cycle
    no maxvalue
    cycle
  )
);

create table t partition of u
    -- missing some commas
    for values from ('2024-01-01'  1) to ('2024-04-01'  5);

create table t partition of u
    -- missing some commas
    for values in (1  2  3);

-- exclude missing a comma
create table t (
  a int,
  b text,
  exclude using btree ( a with buzz.> b with <) 
);

create table z (
  a int
)
-- ^ missing semi

with t as (
  select 1
)
select * from t;

-- WITHOUT OVERLAPS is only valid w/ PRIMARY KEY or UNIQUE constraint
create table t (a int, foreign key (a without overlaps) references u (c));

-- PERIOD must be the last column in a FOREIGN KEY column list
create table t (a int, b daterange, foreign key (period b, a) references u (c, period d));

-- trailing comma in a parenthesized default expression
create table error_tbl (i int default (100, ));

-- an empty partition bound list is a syntax error in postgres
create table t partition of p for values in ();
create table t partition of p for values in (/* c */);
create table t partition of p for values from () to (1);
create table t partition of p for values from (1) to ();

-- enforced isn't a type in a typed table
create table t of ty (x enforced);
create table t partition of p (x enforced) default;

create table t (a int, unique (a) include (true));

create table t (a int, constraint check check (true));

create table t (a int unique nulls not);
