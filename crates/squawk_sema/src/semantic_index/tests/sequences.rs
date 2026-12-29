use insta::assert_snapshot;

use super::check;

#[test]
fn composite_type_sequence_name_collision() {
    assert_snapshot!(check("
create sequence s;
create type s as (
  a int
);

drop sequence s;
create type s as (
  a int
);
"), @"
    error: relation `s` already exists
      ╭▸ 
    3 │ create type s as (
      ╰╴            ━
    ");
}

#[test]
fn temporary_sequence_logged_status() {
    assert_snapshot!(check("
create temp sequence s;
alter sequence s set logged;
alter sequence s set unlogged;

create sequence permanent;
alter sequence permanent set logged;
alter sequence permanent set unlogged;
"), @"
    error: cannot change the logged status of temporary sequence `s`
      ╭▸ 
    3 │ alter sequence s set logged;
      ╰╴                 ━━━━━━━━━━
    error: cannot change the logged status of temporary sequence `s`
      ╭▸ 
    4 │ alter sequence s set unlogged;
      ╰╴                 ━━━━━━━━━━━━
    ");
}

#[test]
fn owned_sequence_schema_move() {
    assert_snapshot!(check("
create table t (a serial);
create schema s;
alter sequence t_a_seq set schema s;

alter table t set schema s;
alter sequence s.t_a_seq restart;

create sequence unowned;
alter sequence unowned set schema s;
"), @"
    error: cannot move owned sequence `t_a_seq` to another schema
      ╭▸ 
    4 │ alter sequence t_a_seq set schema s;
      ╰╴                                  ━
    ");
}

#[test]
fn sequence_owner_schema() {
    assert_snapshot!(check("
create schema s;
create table s.t (a int);
create sequence seq owned by s.t.a;

create sequence other;
alter sequence other owned by s.t.a;

create temp table tmp (a int);
create sequence permanent owned by tmp.a;

create sequence s.valid owned by s.t.a;
create temp sequence temp_valid owned by tmp.a;
"), @"
    error: sequence `seq` must be in the same schema as its owning table
      ╭▸ 
    4 │ create sequence seq owned by s.t.a;
      ╰╴                ━━━
    error: sequence `other` must be in the same schema as its owning table
      ╭▸ 
    7 │ alter sequence other owned by s.t.a;
      ╰╴                     ━━━━━━━━━━━━━━
    error: sequence `permanent` must be in the same schema as its owning table
       ╭▸ 
    10 │ create sequence permanent owned by tmp.a;
       ╰╴                ━━━━━━━━━
    ");
}

#[test]
fn sequence_restart_above_maximum() {
    assert_snapshot!(check("
create sequence s minvalue 1 maxvalue 5;
alter sequence s restart with 6;

alter sequence s maxvalue 10;
alter sequence s restart with 6;
"), @"
    error: `restart` value (6) cannot be greater than `maxvalue` (5)
      ╭▸ 
    3 │ alter sequence s restart with 6;
      ╰╴                              ━
    ");
}

#[test]
fn sequence_restart_below_minimum() {
    assert_snapshot!(check("
create sequence s minvalue 1 maxvalue 5;
alter sequence s restart with 0;

alter sequence s restart with 1;
alter sequence s restart with 5;
"), @"
    error: `restart` value (0) cannot be less than `minvalue` (1)
      ╭▸ 
    3 │ alter sequence s restart with 0;
      ╰╴                              ━
    ");
}

#[test]
fn identity_sequence_ownership() {
    assert_snapshot!(check("
create table t (a int generated always as identity);
alter sequence t_a_seq owned by none;
alter sequence t_a_seq owned by t.a;

create table u (a serial);
alter sequence u_a_seq owned by none;

drop table t;
alter sequence t_a_seq restart;
"), @"
    error: cannot change ownership of identity sequence `t_a_seq`
      ╭▸ 
    3 │ alter sequence t_a_seq owned by none;
      ╰╴                       ━━━━━━━━━━━━━
    error: cannot change ownership of identity sequence `t_a_seq`
      ╭▸ 
    4 │ alter sequence t_a_seq owned by t.a;
      ╰╴                       ━━━━━━━━━━━━
    error: cannot find relation `t_a_seq`
       ╭▸ 
    10 │ alter sequence t_a_seq restart;
       │                ━━━━━━━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    10 - alter sequence t_a_seq restart;
    10 + alter sequence u_a_seq restart;
       ╰╴
    ");
}

#[test]
fn drop_sequence_with_defaults() {
    assert_snapshot!(check("
create table t (a serial);
drop sequence t_a_seq;

create sequence s;
create table u (a int default nextval('s'));
drop sequence s;

alter table t alter column a drop default;
drop sequence t_a_seq;

drop sequence s cascade;
select a from u;
"), @"
    error: cannot drop sequence `t_a_seq` because other objects depend on it
      ╭▸ 
    3 │ drop sequence t_a_seq;
      │               ━━━━━━━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    3 │ drop sequence t_a_seq cascade;
      ╰╴                      +++++++
    error: cannot drop sequence `s` because other objects depend on it
      ╭▸ 
    7 │ drop sequence s;
      │               ━
      ╰╴
    help: use `cascade` to drop the dependent objects too
      ╭╴
    7 │ drop sequence s cascade;
      ╰╴                +++++++
    ");
}

#[test]
fn identity_and_altered_sequence_options() {
    assert_snapshot!(check("
create table t1 (
  a int generated always as identity (
    increment 0
  )
);

create table t2 (
  a int generated always as identity (
    start with 0
    minvalue 1
  )
);

create table t3 (
  a smallint generated always as identity (
    maxvalue 40000
  )
);

create table t4 (a int generated always as identity);
alter table t4 alter column a set increment by 0;
alter table t4 alter column a set maxvalue 5000000000;
alter table t4 alter column a restart with 0;
alter table t4 alter column a type text;
alter table t4 alter column a type numeric;

create table t5 (
  a int8 generated always as identity (
    maxvalue 3000000000
  )
);
alter table t5 alter column a type int;

create sequence s1 as int;
alter sequence s1 as text;

create sequence s2 as int maxvalue 100000;
alter sequence s2 as int2;

create sequence s3 start 100000;
alter sequence s3 as int2;

create sequence valid as int;
alter sequence valid as int2;
alter sequence valid restart with 32767;

begin;
alter sequence valid maxvalue 100;
rollback;
alter sequence valid restart with 1000;
"), @"
    error: `increment` must not be zero
      ╭▸ 
    4 │     increment 0
      ╰╴              ━
    error: `start` value (0) cannot be less than `minvalue` (1)
       ╭▸ 
    10 │     start with 0
       ╰╴               ━
    error: `maxvalue` (40000) is out of range for sequence type `int2`
       ╭▸ 
    17 │     maxvalue 40000
       ╰╴             ━━━━━
    error: `increment` must not be zero
       ╭▸ 
    22 │ alter table t4 alter column a set increment by 0;
       ╰╴                                               ━
    error: `maxvalue` (5000000000) is out of range for sequence type `int4`
       ╭▸ 
    23 │ alter table t4 alter column a set maxvalue 5000000000;
       ╰╴                                           ━━━━━━━━━━
    error: `restart` value (0) cannot be less than `minvalue` (1)
       ╭▸ 
    24 │ alter table t4 alter column a restart with 0;
       ╰╴                                           ━
    error: identity column `a` must have an integer type
       ╭▸ 
    25 │ alter table t4 alter column a type text;
       │                                    ━━━━
       │
       ╰ help: use `smallint`, `integer`, or `bigint`
    error: identity column `a` must have an integer type
       ╭▸ 
    26 │ alter table t4 alter column a type numeric;
       │                                    ━━━━━━━
       │
       ╰ help: use `smallint`, `integer`, or `bigint`
    error: `maxvalue` (3000000000) is out of range for sequence type `int4`
       ╭▸ 
    33 │ alter table t5 alter column a type int;
       ╰╴                                   ━━━
    error: sequence type must be `smallint`, `integer`, or `bigint`
       ╭▸ 
    36 │ alter sequence s1 as text;
       ╰╴                     ━━━━
    error: `maxvalue` (100000) is out of range for sequence type `int2`
       ╭▸ 
    39 │ alter sequence s2 as int2;
       ╰╴                  ━━━━━━━
    error: `start` value (100000) cannot be greater than `maxvalue` (32767)
       ╭▸ 
    42 │ alter sequence s3 as int2;
       ╰╴                  ━━━━━━━
    ");
}

#[test]
fn sequence_created_and_dropped() {
    assert_snapshot!(check("
create sequence s;
create sequence if not exists s;
create sequence s;
create table s (a int);
alter sequence s restart;
drop sequence s;
drop sequence s;
drop sequence if exists s;
alter sequence s restart;
alter sequence if exists s restart;
"), @"
    error: relation `s` already exists
      ╭▸ 
    4 │ create sequence s;
      ╰╴                ━
    error: relation `s` already exists
      ╭▸ 
    5 │ create table s (a int);
      ╰╴             ━
    error: `s` is not a sequence
      ╭▸ 
    6 │ alter sequence s restart;
      ╰╴               ━
    error: `s` is not a sequence
      ╭▸ 
    7 │ drop sequence s;
      │               ━
      ╰╴
    help: use `drop table` to drop a table
      ╭╴
    7 - drop sequence s;
    7 + drop table s;
      ╰╴
    error: `s` is not a sequence
      ╭▸ 
    8 │ drop sequence s;
      │               ━
      ╰╴
    help: use `drop table` to drop a table
      ╭╴
    8 - drop sequence s;
    8 + drop table s;
      ╰╴
    error: `s` is not a sequence
      ╭▸ 
    9 │ drop sequence if exists s;
      │                         ━
      ╰╴
    help: use `drop table` to drop a table
      ╭╴
    9 - drop sequence if exists s;
    9 + drop table if exists s;
      ╰╴
    error: `s` is not a sequence
       ╭▸ 
    10 │ alter sequence s restart;
       ╰╴               ━
    error: `s` is not a sequence
       ╭▸ 
    11 │ alter sequence if exists s restart;
       ╰╴                         ━
    ");
}

#[test]
fn sequence_options() {
    assert_snapshot!(check("
create table t (a int);
create sequence s1 as bigint increment by 2 start with 10 owned by t.a;
create sequence s2 as nope owned by t.nope;
create sequence s3 owned by nope.a;
create sequence s4 owned by none;
alter sequence s1 owned by t.b;
alter sequence s1 as int no cycle;
"), @"
    error: cannot find type `nope`
      ╭▸ 
    4 │ create sequence s2 as nope owned by t.nope;
      ╰╴                      ━━━━
    error: cannot find column `t.nope`
      ╭▸ 
    4 │ create sequence s2 as nope owned by t.nope;
      ╰╴                                      ━━━━
    error: cannot find relation `nope`
      ╭▸ 
    5 │ create sequence s3 owned by nope.a;
      ╰╴                            ━━━━
    error: cannot find column `t.b`
      ╭▸ 
    7 │ alter sequence s1 owned by t.b;
      │                              ━
      ╰╴
    help: a column with a similar name exists
      ╭╴
    7 - alter sequence s1 owned by t.b;
    7 + alter sequence s1 owned by t.a;
      ╰╴
    ");
}

#[test]
fn sequence_kind() {
    assert_snapshot!(check("
create table t (a int);
create sequence s;
drop table s;
drop sequence t;
drop view s;
"), @"
    error: `s` is not a table
      ╭▸ 
    4 │ drop table s;
      │            ━
      ╰╴
    help: use `drop sequence` to drop a sequence
      ╭╴
    4 - drop table s;
    4 + drop sequence s;
      ╰╴
    error: `t` is not a sequence
      ╭▸ 
    5 │ drop sequence t;
      │               ━
      ╰╴
    help: use `drop table` to drop a table
      ╭╴
    5 - drop sequence t;
    5 + drop table t;
      ╰╴
    error: `s` is not a view
      ╭▸ 
    6 │ drop view s;
      │           ━
      ╰╴
    help: use `drop sequence` to drop a sequence
      ╭╴
    6 - drop view s;
    6 + drop sequence s;
      ╰╴
    ");
}

#[test]
fn sequence_columns() {
    assert_snapshot!(check("
create sequence s;
select last_value, log_cnt, is_called, nope from s;
select s.last_value from s;
"), @"
    error: cannot find column `nope`
      ╭▸ 
    3 │ select last_value, log_cnt, is_called, nope from s;
      ╰╴                                       ━━━━
    ");
}

#[test]
fn sequence_schema_and_temp() {
    assert_snapshot!(check("
create schema app;
create sequence app.s;
create temp sequence t;
create unlogged sequence u;
drop sequence s;
drop sequence app.s, t, u;
"), @"
    error: cannot find relation `s`
      ╭▸ 
    6 │ drop sequence s;
      │               ━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    6 - drop sequence s;
    6 + drop sequence t;
      ╰╴
    ");
}

#[test]
fn sequence_rollback() {
    assert_snapshot!(check("
create sequence a;
begin;
create sequence b;
drop sequence a;
rollback;
drop sequence a;
drop sequence b;
"), @"
    error: cannot find relation `b`
      ╭▸ 
    8 │ drop sequence b;
      ╰╴              ━
    ");
}

#[test]
fn identity_sequence() {
    assert_snapshot!(check("
create table t (id int generated always as identity, b int generated by default as identity (start with 10 increment by 2));
alter sequence t_id_seq restart;
alter sequence t_b_seq restart;
select last_value from t_id_seq;
drop sequence t_id_seq;
drop sequence t_id_seq;
"), @"
    error: cannot find relation `t_id_seq`
      ╭▸ 
    7 │ drop sequence t_id_seq;
      │               ━━━━━━━━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    7 - drop sequence t_id_seq;
    7 + drop sequence t_b_seq;
      ╰╴
    ");
}

#[test]
fn serial_sequence() {
    assert_snapshot!(check("
create table t (id serial, b bigserial, c smallserial not null, d pg_catalog.int4);
alter sequence t_id_seq restart;
alter sequence t_b_seq restart;
alter sequence t_c_seq restart;
alter sequence t_d_seq restart;
alter table t add column e serial8;
select nextval('t_e_seq');
alter table t drop constraint t_id_not_null;
alter table t drop constraint t_e_not_null;
alter table t drop column b;
alter sequence t_b_seq restart;
drop table t;
alter sequence t_id_seq restart;
"), @"
    error: cannot find relation `t_d_seq`
      ╭▸ 
    6 │ alter sequence t_d_seq restart;
      │                ━━━━━━━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    6 - alter sequence t_d_seq restart;
    6 + alter sequence t_c_seq restart;
      ╰╴
    error: cannot find relation `t_b_seq`
       ╭▸ 
    12 │ alter sequence t_b_seq restart;
       │                ━━━━━━━
       ╰╴
    help: a relation with a similar name exists
       ╭╴
    12 - alter sequence t_b_seq restart;
    12 + alter sequence t_e_seq restart;
       ╰╴
    error: cannot find relation `t_id_seq`
       ╭▸ 
    14 │ alter sequence t_id_seq restart;
       ╰╴               ━━━━━━━━
    ");
}

#[test]
fn identity_sequence_name() {
    assert_snapshot!(check("
create schema app;
create table t (id int generated always as identity (sequence name app.ids));
create table u (id int generated always as identity (sequence name app.ids));
alter sequence app.ids restart;
alter sequence t_id_seq restart;
"), @"
    error: relation `ids` already exists
      ╭▸ 
    4 │ create table u (id int generated always as identity (sequence name app.ids));
      ╰╴                                                                       ━━━
    error: cannot find relation `t_id_seq`
      ╭▸ 
    6 │ alter sequence t_id_seq restart;
      ╰╴               ━━━━━━━━
    ");
}

#[test]
fn identity_sequence_name_collision() {
    assert_snapshot!(check("
create table t_id_seq (a int);
create table t (id int generated always as identity);
alter sequence t_id_seq1 restart;
"), @"no diagnostics");
}

#[test]
fn identity_sequence_options() {
    assert_snapshot!(check("
create table t (id int generated always as identity (as nope owned by nope.a));
"), @"
    error: cannot find type `nope`
      ╭▸ 
    2 │ create table t (id int generated always as identity (as nope owned by nope.a));
      ╰╴                                                        ━━━━
    error: cannot find relation `nope`
      ╭▸ 
    2 │ create table t (id int generated always as identity (as nope owned by nope.a));
      ╰╴                                                                      ━━━━
    ");
}

#[test]
fn identity_sequence_temp() {
    assert_snapshot!(check("
create temp table t (id int generated always as identity (sequence name s));
alter sequence pg_temp.s restart;
alter sequence public.s restart;
"), @"
    error: cannot find relation `s`
      ╭▸ 
    4 │ alter sequence public.s restart;
      ╰╴                      ━
    ");
}

#[test]
fn sequence_functions() {
    assert_snapshot!(check(r#"
create schema app;
create sequence s;
create sequence app."My Seq";
create table t (a int);
select nextval('s'), currval('public.s'), setval('s', 10), setval('s', 10, false);
select nextval('app."My Seq"'), nextval('S'), nextval('s'::regclass), pg_catalog.nextval('s'::pg_catalog.regclass);
select nextval('nope'), currval('nope.s'), setval('t', 1), nextval('app.my seq');
select nextval('nope'::text), nextval(s);
"#), @"
    error: cannot find relation `nope`
      ╭▸ 
    8 │ select nextval('nope'), currval('nope.s'), setval('t', 1), nextval('app.my seq');
      ╰╴                ━━━━
    error: cannot find schema `nope`
      ╭▸ 
    8 │ select nextval('nope'), currval('nope.s'), setval('t', 1), nextval('app.my seq');
      ╰╴                                 ━━━━
    error: cannot find relation `s`
      ╭▸ 
    8 │ select nextval('nope'), currval('nope.s'), setval('t', 1), nextval('app.my seq');
      ╰╴                                      ━
    error: `t` is not a sequence
      ╭▸ 
    8 │ select nextval('nope'), currval('nope.s'), setval('t', 1), nextval('app.my seq');
      ╰╴                                                   ━
    error: cannot find column `s`
      ╭▸ 
    9 │ select nextval('nope'::text), nextval(s);
      ╰╴                                      ━
    ");
}

#[test]
fn sequence_functions_identity() {
    assert_snapshot!(check("
create table t (id int generated always as identity);
select nextval('t_id_seq');
drop table t;
select nextval('t_id_seq');
"), @"
    error: cannot find relation `t_id_seq`
      ╭▸ 
    5 │ select nextval('t_id_seq');
      ╰╴                ━━━━━━━━
    ");
}

#[test]
fn alter_sequence_rename() {
    assert_snapshot!(check("
create table t (a int);
create sequence s;
alter sequence s rename to s2;
select last_value from s;
select last_value from s2;
alter sequence s2 rename to t;
alter sequence nope rename to x;
alter sequence if exists nope rename to x;
"), @"
    error: cannot find relation `s`
      ╭▸ 
    5 │ select last_value from s;
      │                        ━
      ╰╴
    help: a relation with a similar name exists
      ╭╴
    5 │ select last_value from s2;
      ╰╴                        +
    error: relation `t` already exists
      ╭▸ 
    7 │ alter sequence s2 rename to t;
      ╰╴                            ━
    error: cannot find relation `nope`
      ╭▸ 
    8 │ alter sequence nope rename to x;
      ╰╴               ━━━━
    ");
}

#[test]
fn alter_sequence_set_schema() {
    assert_snapshot!(check("
create schema sc;
create sequence s;
alter sequence s set schema sc;
select last_value from s;
select last_value from sc.s;
alter sequence sc.s set schema nope;
"), @"
    error: cannot find relation `s`
      ╭▸ 
    5 │ select last_value from s;
      ╰╴                       ━
    error: cannot find schema `nope`
      ╭▸ 
    7 │ alter sequence sc.s set schema nope;
      ╰╴                               ━━━━
    ");
}

#[test]
fn alter_table_alter_column_identity() {
    assert_snapshot!(check("
create table t (a int not null);
alter table t alter column a add generated always as identity (sequence name t_seq);
select last_value from t_seq;
alter table t alter column a set increment by 2, alter column a restart;

create table u (a int not null);
alter table u alter column a add generated by default as identity (owned by nope.x);
"), @"
    error: cannot find relation `nope`
      ╭▸ 
    8 │ alter table u alter column a add generated by default as identity (owned by nope.x);
      ╰╴                                                                            ━━━━
    ");
}

#[test]
fn alter_table_drop_identity() {
    assert_snapshot!(check("
create table t (a int generated always as identity, b int not null, c int);
select last_value from t_a_seq;
alter table t alter column a drop identity;
select last_value from t_a_seq;
alter table t alter column a drop identity;
alter table t alter column a drop identity if exists;
alter table t alter column nope drop identity;
alter table t alter column b add generated by default as identity (sequence name b_seq);
begin;
alter table t alter column b drop identity;
rollback;
select last_value from b_seq;
create sequence owned_seq owned by t.c;
alter table t alter column c drop identity;
select last_value from owned_seq;
create table u (like t);
alter table u alter column a drop identity;
"), @"
    error: cannot find relation `t_a_seq`
      ╭▸ 
    5 │ select last_value from t_a_seq;
      ╰╴                       ━━━━━━━
    error: column `t.a` is not an identity column
      ╭▸ 
    6 │ alter table t alter column a drop identity;
      ╰╴                           ━
    error: cannot find column `nope`
      ╭▸ 
    8 │ alter table t alter column nope drop identity;
      ╰╴                           ━━━━
    error: column `t.c` is not an identity column
       ╭▸ 
    15 │ alter table t alter column c drop identity;
       ╰╴                           ━
    ");
}

#[test]
fn serial_column_types() {
    assert_snapshot!(check("
create table t(a serial, b serial4, c smallserial, d serial2, e bigserial, f serial8);
alter table t add column g bigserial;
select 1::serial;
create table u(a public.serial);
"), @"
    error: cannot find type `serial`
      ╭▸ 
    4 │ select 1::serial;
      ╰╴          ━━━━━━
    error: cannot find type `serial`
      ╭▸ 
    5 │ create table u(a public.serial);
      ╰╴                        ━━━━━━
    ");
}

#[test]
fn identity_column_drop_default() {
    assert_snapshot!(check("
create table t (
  a int generated always as identity,
  b int generated by default as identity
);
alter table t alter column a drop default;
alter table t alter column b drop default;
"), @"
    error: column `t.a` is an identity column
      ╭▸ 
    6 │ alter table t alter column a drop default;
      │                            ━
      │
      ╰ help: use `drop identity` instead
    error: column `t.b` is an identity column
      ╭▸ 
    7 │ alter table t alter column b drop default;
      │                            ━
      │
      ╰ help: use `drop identity` instead
    ");
}

#[test]
fn identity_column_set_default() {
    assert_snapshot!(check("
create table t (a int generated always as identity);
alter table t alter column a set default 1;
"), @"
    error: column `t.a` is an identity column
      ╭▸ 
    3 │ alter table t alter column a set default 1;
      ╰╴                           ━
    ");
}

#[test]
fn identity_column_set_default_after_drop_identity() {
    assert_snapshot!(check("
create table t (a int generated always as identity);
alter table t alter column a drop identity;
alter table t alter column a set default 1;
"), @"no diagnostics");
}

#[test]
fn generated_column_set_default() {
    assert_snapshot!(check("
create table t (
  a int,
  b int generated always as (a + 1) stored,
  c int generated always as (a + 2) virtual
);
alter table t alter column b set default 1;
alter table t alter column c set default 1;
"), @"
    error: column `t.b` is a generated column
      ╭▸ 
    7 │ alter table t alter column b set default 1;
      │                            ━
      │
      ╰ help: use `set expression` instead
    error: column `t.c` is a generated column
      ╭▸ 
    8 │ alter table t alter column c set default 1;
      │                            ━
      │
      ╰ help: use `set expression` instead
    ");
}

#[test]
fn generated_stored_column_drop_default() {
    assert_snapshot!(check("
create table t (
  a int,
  b int generated always as (a + 1) stored
);
alter table t alter column b drop default;
"), @"
    error: column `t.b` is a generated column
      ╭▸ 
    6 │ alter table t alter column b drop default;
      │                            ━
      │
      ╰ help: use `drop expression` instead
    ");
}

#[test]
fn generated_stored_column_drop_default_after_set_expression() {
    assert_snapshot!(check("
create table t (
  a int,
  b int generated always as (a + 1) stored
);
alter table t alter column b set expression as(a + 2);
alter table t alter column b drop default;
"), @"
    error: column `t.b` is a generated column
      ╭▸ 
    7 │ alter table t alter column b drop default;
      │                            ━
      │
      ╰ help: use `drop expression` instead
    ");
}

#[test]
fn generated_virtual_column_drop_default() {
    assert_snapshot!(check("
create table t (
  a int,
  b int generated always as (a + 1) virtual,
  c int generated always as (a + 2)
);
alter table t alter column b drop default;
alter table t alter column c drop default;
"), @"
    error: column `t.b` is a generated column
      ╭▸ 
    7 │ alter table t alter column b drop default;
      ╰╴                           ━
    error: column `t.c` is a generated column
      ╭▸ 
    8 │ alter table t alter column c drop default;
      ╰╴                           ━
    ");
}

#[test]
fn generated_column_set_default_after_drop_expression() {
    assert_snapshot!(check("
create table t (
  a int,
  b int generated always as (a + 1) stored
);
alter table t alter column b drop expression;
alter table t alter column b set default 1;
"), @"no diagnostics");
}

#[test]
fn sequence_has_no_row_type() {
    assert_snapshot!(check("
create sequence s;
create domain s as int;
create domain d as int;
create sequence s2;
alter sequence s2 rename to d;
create type c as (a int);
alter sequence d rename to c;
"), @"
    error: type `c` already exists
      ╭▸ 
    8 │ alter sequence d rename to c;
      ╰╴                           ━
    ");
}

#[test]
fn drop_sequence_repeated() {
    assert_snapshot!(check("
create sequence s;
drop sequence s, s;
"), @"no diagnostics");
}

#[test]
fn set_logged_on_sequence() {
    assert_snapshot!(check("
create sequence s;
alter table s set unlogged;
alter table s set logged;
create view v as
  select 1 a;
alter table v set unlogged;
"), @"
    error: `v` is not a table or sequence
      ╭▸ 
    7 │ alter table v set unlogged;
      ╰╴            ━
    ");
}

#[test]
fn alter_sequence_owned_by() {
    assert_snapshot!(check("
create table t (a int);
create sequence s;
alter sequence s owned by t.a;
drop table t;
create sequence s;

create schema z;
create table u (a int);
create sequence s2;
alter sequence s2 owned by u.a;
alter table u set schema z;
select nextval('z.s2');
"), @"no diagnostics");
}

#[test]
fn alter_sequence_owned_by_none() {
    assert_snapshot!(check("
create table t (a int);
create sequence s owned by t.a;
alter sequence s owned by none;
drop table t;
select nextval('s');
"), @"no diagnostics");
}

#[test]
fn create_sequence_if_not_exists_skips_owned_by() {
    assert_snapshot!(check("
create sequence s;
create sequence if not exists s owned by t.c;
"), @"no diagnostics");
}

#[test]
fn identity_column_not_null_constraint() {
    assert_snapshot!(check("
create table t (a int, c int generated always as identity);
comment on constraint t_c_not_null on t is 'x';

create table u (a int);
alter table u add column c int generated always as identity;
comment on constraint u_c_not_null on u is 'x';
"), @"no diagnostics");
}

#[test]
fn sequence_owned_by_view() {
    assert_snapshot!(check("
create view v as
  select 1 as a;
create sequence q1 owned by v.a;
create sequence q2;
alter sequence q2 owned by v.a;
drop view v cascade;
select nextval('q1');

create materialized view m as
  select 1 as a;
create sequence q3 owned by m.a;
"), @"
    error: cannot find relation `q1`
      ╭▸ 
    8 │ select nextval('q1');
      ╰╴                ━━
    error: `m` is not a table, view, or foreign table
       ╭▸ 
    12 │ create sequence q3 owned by m.a;
       ╰╴                            ━
    ");
}

#[test]
fn sequence_whole_row() {
    assert_snapshot!(check("
create sequence s;
select s from s;

select s.last_value, s.* from s;
"), @"
    error: sequence `s` does not have a row type
      ╭▸ 
    3 │ select s from s;
      ╰╴       ━
    ");
}

#[test]
fn currval_before_nextval() {
    assert_snapshot!(check("
create sequence s;
select currval('s');

select nextval('s');
select currval('s');
create table t (
  id serial,
  a int
);
insert into t (a) values (1);
select currval('t_id_seq');
create sequence u;
create view v as
  select currval('u');
"), @"
    error: `currval` of sequence `s` is not yet defined in this session
      ╭▸ 
    3 │ select currval('s');
      │        ━━━━━━━━━━━━
      │
      ╰ help: call `nextval` on the sequence first
    ");
}

#[test]
fn sequence_option_values() {
    assert_snapshot!(check("
create sequence s1 minvalue 10 maxvalue 5;
create sequence s2 increment by -1 minvalue 20;
create sequence s5 as smallint maxvalue 40000;
create sequence s6 as smallint minvalue -40000;
create sequence s7 start with 0 minvalue 1;
create sequence s8 minvalue 1 maxvalue 5 start with 6;
create sequence s9 increment by 0;
create sequence s10 cache 0;
create sequence s11 as text;
create sequence s14 sequence name x owned by none;

create sequence s3 minvalue 1 maxvalue 5;
create sequence s4 increment by -1;
create sequence s12 as int4;
create sequence s13 as pg_catalog.int8;
"), @"
    error: `minvalue` (10) must be less than `maxvalue` (5)
      ╭▸ 
    2 │ create sequence s1 minvalue 10 maxvalue 5;
      ╰╴                            ━━
    error: `minvalue` (20) must be less than `maxvalue` (-1)
      ╭▸ 
    3 │ create sequence s2 increment by -1 minvalue 20;
      ╰╴                                            ━━
    error: `maxvalue` (40000) is out of range for sequence type `int2`
      ╭▸ 
    4 │ create sequence s5 as smallint maxvalue 40000;
      ╰╴                                        ━━━━━
    error: `minvalue` (-40000) is out of range for sequence type `int2`
      ╭▸ 
    5 │ create sequence s6 as smallint minvalue -40000;
      ╰╴                                        ━━━━━━
    error: `start` value (0) cannot be less than `minvalue` (1)
      ╭▸ 
    6 │ create sequence s7 start with 0 minvalue 1;
      ╰╴                              ━
    error: `start` value (6) cannot be greater than `maxvalue` (5)
      ╭▸ 
    7 │ create sequence s8 minvalue 1 maxvalue 5 start with 6;
      ╰╴                                                    ━
    error: `increment` must not be zero
      ╭▸ 
    8 │ create sequence s9 increment by 0;
      ╰╴                                ━
    error: `cache` (0) must be greater than zero
      ╭▸ 
    9 │ create sequence s10 cache 0;
      ╰╴                          ━
    error: sequence type must be `smallint`, `integer`, or `bigint`
       ╭▸ 
    10 │ create sequence s11 as text;
       ╰╴                       ━━━━
    error: `sequence name` is only allowed in identity column options
       ╭▸ 
    11 │ create sequence s14 sequence name x owned by none;
       ╰╴                    ━━━━━━━━━━━━━━━
    ");
}
