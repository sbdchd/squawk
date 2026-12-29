use insta::assert_snapshot;

use super::check;

#[test]
fn natural_logarithm_of_zero() {
    assert_snapshot!(check("
select ln(0);
select ln(-0.0);
select ln(0::float8);

select ln(1);
select ln(1e-1000);
select ln(null::numeric);
select ln('NaN'::float8);
"), @"
    error: invalid arguments to `ln`: logarithm is undefined at zero
      ╭▸ 
    2 │ select ln(0);
      ╰╴          ━
    error: invalid arguments to `ln`: logarithm is undefined at zero
      ╭▸ 
    3 │ select ln(-0.0);
      ╰╴          ━━━━
    error: invalid arguments to `ln`: logarithm is undefined at zero
      ╭▸ 
    4 │ select ln(0::float8);
      ╰╴          ━━━━━━━━━
    ");
}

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
