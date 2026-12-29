use insta::assert_snapshot;

use super::check;

#[test]
fn negative_square_root() {
    assert_snapshot!(check("
select sqrt(-1);
select sqrt((-1)::float8);

select sqrt(0);
select sqrt(1);
select sqrt('NaN'::float8);
select sqrt(null::numeric);
select sqrt(a) from (values (-1)) t (a);
select coalesce(1, sqrt(-1));
"), @"
    error: invalid arguments to `sqrt`: square root requires a nonnegative value
      ╭▸ 
    2 │ select sqrt(-1);
      ╰╴            ━━
    error: invalid arguments to `sqrt`: square root requires a nonnegative value
      ╭▸ 
    3 │ select sqrt((-1)::float8);
      ╰╴            ━━━━━━━━━━━━
    ");
}
