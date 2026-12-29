use insta::assert_snapshot;

use super::check;

#[test]
fn unresolved_cursor() {
    assert_snapshot!(check("
create table t (a int);
update t set a = 1 where current of c;
begin;
declare c cursor for select a from t;
declare d cursor with hold for select a from t;
savepoint sp;
declare e cursor for select a from t;
rollback to sp;
fetch c;
fetch e;
close c;
fetch c;
commit;
fetch d;
delete from t where current of c;
begin;
declare f cursor for select a from t;
close all;
fetch d;
fetch f;
"), @"
    error: cannot find cursor `c`
      ╭▸ 
    3 │ update t set a = 1 where current of c;
      ╰╴                                    ━
    error: cannot find cursor `e`
       ╭▸ 
    11 │ fetch e;
       ╰╴      ━
    error: cannot find cursor `c`
       ╭▸ 
    13 │ fetch c;
       ╰╴      ━
    error: cannot find cursor `c`
       ╭▸ 
    16 │ delete from t where current of c;
       ╰╴                               ━
    error: cannot find cursor `d`
       ╭▸ 
    20 │ fetch d;
       ╰╴      ━
    error: cannot find cursor `f`
       ╭▸ 
    21 │ fetch f;
       ╰╴      ━
    ");
}

#[test]
fn cursor_opened_by_function() {
    assert_snapshot!(check("
create function f(refcursor) returns refcursor
  language plpgsql
  as $$ begin open $1 for select 1; return $1; end $$;
select f('cx');
fetch all from cx;
close cx;

fetch all from nope;
"), @"
    error: cannot find cursor `nope`
      ╭▸ 
    9 │ fetch all from nope;
      ╰╴               ━━━━
    ");
}

#[test]
fn where_current_of_unpositioned_cursor() {
    assert_snapshot!(check("
create table t (a int);
begin;
declare c cursor
for select * from t;
delete from t where current of c;

fetch c;
update t set a = 1 where current of c;
commit;
"), @"
    error: cursor `c` is not positioned on a row
      ╭▸ 
    6 │ delete from t where current of c;
      │                                ━
      │
      ╰ help: `fetch` a row from the cursor first
    ");
}

#[test]
fn locking_cursor_options() {
    assert_snapshot!(check("
create table t (a int);

declare c1 cursor with hold for select * from t for update;
declare c2 scroll cursor for select * from t for update;
declare c3 insensitive cursor for select a from t for update;

declare c4 cursor for select * from t for update;
declare c5 scroll cursor with hold for select * from t;
"), @"
    error: `with hold` cursors cannot use locking clauses
      ╭▸ 
    4 │ declare c1 cursor with hold for select * from t for update;
      ╰╴                                                ━━━━━━━━━━
    error: `scroll` cursors cannot use locking clauses
      ╭▸ 
    5 │ declare c2 scroll cursor for select * from t for update;
      ╰╴                                             ━━━━━━━━━━
    error: `insensitive` cursors cannot use locking clauses
      ╭▸ 
    6 │ declare c3 insensitive cursor for select a from t for update;
      ╰╴                                                  ━━━━━━━━━━
    ");
}

#[test]
fn data_modifying_cte_in_cursor() {
    assert_snapshot!(check("
create table t (a int);

declare c cursor for with d as (delete from t returning a) select * from d;

declare e cursor for with d as (select a from t) select * from d;
"), @"
    error: cursors cannot contain data-modifying `with` queries
      ╭▸ 
    4 │ declare c cursor for with d as (delete from t returning a) select * from d;
      ╰╴                          ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}
