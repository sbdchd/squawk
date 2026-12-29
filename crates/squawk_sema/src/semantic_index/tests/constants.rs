use insta::assert_snapshot;

use super::check;

#[test]
fn integer_division_by_zero() {
    assert_snapshot!(check("
select 1 / 0;
select -1 / (0);

select 1 / 2;
select null / 0;
select 1 / null;
select a / 0 from (values (1)) t (a);

create function safe_div(int, int) returns int
  language sql
  return 1;
create operator / (
  function = safe_div,
  leftarg = int,
  rightarg = int
);
select 1 operator(public./) 0;
"), @"
    error: division by zero
      ╭▸ 
    2 │ select 1 / 0;
      ╰╴       ━━━━━
    error: division by zero
      ╭▸ 
    3 │ select -1 / (0);
      ╰╴       ━━━━━━━━
    ");
}
