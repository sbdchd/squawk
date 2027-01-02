use insta::assert_snapshot;

use super::check;

#[test]
fn float_arithmetic_underflow() {
    assert_snapshot!(check("
select 1e-308::float8 / 1e308;
select 1e-308::float8 * 1e-308;
select 1e-30::float4 / 1e30::float4;

select 0::float8 / 1e308;
select 1::float8 / 'Infinity'::float8;
select 1e-300::float8 / 10;
select null::float8 / 1e308;
"), @"
    error: floating-point underflow
      ╭▸ 
    2 │ select 1e-308::float8 / 1e308;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━
    error: floating-point underflow
      ╭▸ 
    3 │ select 1e-308::float8 * 1e-308;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━
    error: floating-point underflow
      ╭▸ 
    4 │ select 1e-30::float4 / 1e30::float4;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn float_multiplication_overflow() {
    assert_snapshot!(check("
select 1e308::float8 * 10;
select 3e38::float4 * 10::float4;

select 1e307::float8 * 10;
select 3e38::float4 * 10::float8;
select 'Infinity'::float8 * 10;
select 'NaN'::float8 * 10;
select null::float8 * 10;
"), @"
    error: floating-point overflow
      ╭▸ 
    2 │ select 1e308::float8 * 10;
      ╰╴       ━━━━━━━━━━━━━━━━━━
    error: floating-point overflow
      ╭▸ 
    3 │ select 3e38::float4 * 10::float4;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn integer_gcd_overflow() {
    assert_snapshot!(check("
select gcd(-2147483648, 0);
select gcd(0, -2147483648);
select gcd(-2147483648, -2147483648);
select gcd(-9223372036854775808, 0);

select gcd(-2147483648, 2);
select gcd(0, 0);
select gcd((-2147483648)::numeric, 0);
select gcd(null::int, 0);
"), @"
    error: `int4` arithmetic result is out of range
      ╭▸ 
    2 │ select gcd(-2147483648, 0);
      ╰╴       ━━━━━━━━━━━━━━━━━━━
    error: `int4` arithmetic result is out of range
      ╭▸ 
    3 │ select gcd(0, -2147483648);
      ╰╴       ━━━━━━━━━━━━━━━━━━━
    error: `int4` arithmetic result is out of range
      ╭▸ 
    4 │ select gcd(-2147483648, -2147483648);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    error: `int8` arithmetic result is out of range
      ╭▸ 
    5 │ select gcd(-9223372036854775808, 0);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn integer_abs_overflow() {
    assert_snapshot!(check("
select abs(-2147483648);
select abs((-32768)::int2);
select abs(-9223372036854775808);

select abs(-2147483647);
select abs((-2147483648)::numeric);
select abs(null::int);
"), @"
    error: `int4` arithmetic result is out of range
      ╭▸ 
    2 │ select abs(-2147483648);
      ╰╴           ━━━━━━━━━━━
    error: `int2` arithmetic result is out of range
      ╭▸ 
    3 │ select abs((-32768)::int2);
      ╰╴           ━━━━━━━━━━━━━━
    error: `int8` arithmetic result is out of range
      ╭▸ 
    4 │ select abs(-9223372036854775808);
      ╰╴           ━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn integer_multiplication_overflow() {
    assert_snapshot!(check("
select -2147483648 * -1;
select 32767::int2 * 2::int2;
select 9223372036854775807 * 2;

select -2147483648 * 1;
select 32767::int2 * 2;
select 2147483647::numeric * 2;
"), @"
    error: `int4` arithmetic result is out of range
      ╭▸ 
    2 │ select -2147483648 * -1;
      ╰╴       ━━━━━━━━━━━━━━━━
    error: `int2` arithmetic result is out of range
      ╭▸ 
    3 │ select 32767::int2 * 2::int2;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━
    error: `int8` arithmetic result is out of range
      ╭▸ 
    4 │ select 9223372036854775807 * 2;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn smallint_addition_overflow() {
    assert_snapshot!(check("
select 32767::int2 + 1::int2;
select (-32768)::int2 + (-1)::int2;

select 32767::int2 + 0::int2;
select 32767::int2 + 1;
select null::int2 + 32767::int2;
"), @"
    error: `int2` arithmetic result is out of range
      ╭▸ 
    2 │ select 32767::int2 + 1::int2;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━
    error: `int2` arithmetic result is out of range
      ╭▸ 
    3 │ select (-32768)::int2 + (-1)::int2;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn bigint_addition_overflow() {
    assert_snapshot!(check("
select 9223372036854775807 + 1;
select -9223372036854775808 + -1;

select 9223372036854775807 + 0;
select -9223372036854775808 + 0;
select 9223372036854775807::numeric + 1;
"), @"
    error: `int8` arithmetic result is out of range
      ╭▸ 
    2 │ select 9223372036854775807 + 1;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━
    error: `int8` arithmetic result is out of range
      ╭▸ 
    3 │ select -9223372036854775808 + -1;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn integer_addition_overflow() {
    assert_snapshot!(check("
select 2147483647 + 1;
select -2147483648 + -1;

select 2147483647 + 0;
select -2147483648 + 0;
select null::int + 2147483647;
select case when false then 2147483647 + 1 else 0 end;
"), @"
    error: `int4` arithmetic result is out of range
      ╭▸ 
    2 │ select 2147483647 + 1;
      ╰╴       ━━━━━━━━━━━━━━
    error: `int4` arithmetic result is out of range
      ╭▸ 
    3 │ select -2147483648 + -1;
      ╰╴       ━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn short_circuited_constants() {
    assert_snapshot!(check("
select case when false then 1 / 0 else 1 end;
select coalesce(1, 1 / 0);
select coalesce(1, div(1, 0));
select false and 1 / 0 > 0;
select true or 1 / 0 > 0;
"), @"no diagnostics");
}

#[test]
fn nested_call_constants() {
    assert_snapshot!(check("
select abs(1 / 0);
select greatest(1, 1 / 0);
select nullif(1, div(1, 0));
select coalesce(1 / 0, 1);
select coalesce(abs(1 / 0), 1);

select coalesce(1, abs(1 / 0));
select coalesce(null, 1, 1 / 0);
"), @"
    error: division by zero
      ╭▸ 
    2 │ select abs(1 / 0);
      ╰╴           ━━━━━
    error: division by zero
      ╭▸ 
    3 │ select greatest(1, 1 / 0);
      ╰╴                   ━━━━━
    error: division by zero
      ╭▸ 
    4 │ select nullif(1, div(1, 0));
      ╰╴                        ━
    error: division by zero
      ╭▸ 
    5 │ select coalesce(1 / 0, 1);
      ╰╴                ━━━━━
    error: division by zero
      ╭▸ 
    6 │ select coalesce(abs(1 / 0), 1);
      ╰╴                    ━━━━━
    ");
}

#[test]
fn mod_by_zero() {
    assert_snapshot!(check("
select mod(1, 0);
select mod(1::int2, 0::int2);
select mod(1::int8, 0::int8);
select mod(1.5, 0.0);

select mod(1, 2);
select mod(null, 0);
select mod(1.5, 1e-1000);

create function public.mod(int, int) returns int
  language sql
  return 1;
select public.mod(1, 0);
"), @"
    error: division by zero
      ╭▸ 
    2 │ select mod(1, 0);
      ╰╴              ━
    error: division by zero
      ╭▸ 
    3 │ select mod(1::int2, 0::int2);
      ╰╴                    ━━━━━━━
    error: division by zero
      ╭▸ 
    4 │ select mod(1::int8, 0::int8);
      ╰╴                    ━━━━━━━
    error: division by zero
      ╭▸ 
    5 │ select mod(1.5, 0.0);
      ╰╴                ━━━
    ");
}

#[test]
fn div_by_zero() {
    assert_snapshot!(check("
select div(1, 0);
select div(1.5, -0.0);

select div(1, 2);
select div(null, 0);
select div(1, 1e-1000);

create function public.div(int, int) returns int
  language sql
  return 1;
select public.div(1, 0);
"), @"
    error: division by zero
      ╭▸ 
    2 │ select div(1, 0);
      ╰╴              ━
    error: division by zero
      ╭▸ 
    3 │ select div(1.5, -0.0);
      ╰╴                ━━━━
    ");
}

#[test]
fn float_division_by_zero() {
    assert_snapshot!(check("
select 1::float8 / 0;
select 1::float4 / -0.0::float4;
select 1::float4 / 0::float8;

select 1::float8 / 2;
select 'NaN'::float8 / 0;
select null::float8 / 0;
select 1::float8 / 1e-300;
"), @"
    error: division by zero
      ╭▸ 
    2 │ select 1::float8 / 0;
      ╰╴       ━━━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    3 │ select 1::float4 / -0.0::float4;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    4 │ select 1::float4 / 0::float8;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn money_division_by_zero() {
    assert_snapshot!(check("
select '1'::money / 0::int8;
select '1'::money / 0;
select money '1' / 0::int2;
select '1'::money / 0.0::float8;
select '1'::money / 0::float4;

select '1'::money / 2;
select null::money / 0;
select '1'::money / '0'::money;
"), @"
    error: division by zero
      ╭▸ 
    2 │ select '1'::money / 0::int8;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    3 │ select '1'::money / 0;
      ╰╴       ━━━━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    4 │ select money '1' / 0::int2;
      ╰╴       ━━━━━━━━━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    5 │ select '1'::money / 0.0::float8;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    6 │ select '1'::money / 0::float4;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn interval_division_by_zero() {
    assert_snapshot!(check("
select interval '1 day' / 0;
select '1 day'::interval / 0.0;
select interval '1 day' / -0.0::float8;

select interval '1 day' / 2;
select null::interval / 0;
select interval '1 day' / null;
"), @"
    error: division by zero
      ╭▸ 
    2 │ select interval '1 day' / 0;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    3 │ select '1 day'::interval / 0.0;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    4 │ select interval '1 day' / -0.0::float8;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn integer_remainder_by_zero() {
    assert_snapshot!(check("
select 1 % 0;
select 1::int2 % 0::int2;
select 1::int8 % 0::int8;

select 1 % 2;
select null::int % 0;
"), @"
    error: division by zero
      ╭▸ 
    2 │ select 1 % 0;
      ╰╴       ━━━━━
    error: division by zero
      ╭▸ 
    3 │ select 1::int2 % 0::int2;
      ╰╴       ━━━━━━━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    4 │ select 1::int8 % 0::int8;
      ╰╴       ━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn numeric_remainder_by_zero() {
    assert_snapshot!(check("
select 1::numeric % 0;
select 1.5 % 0.0;

select 1::numeric % 2;
select 1::numeric % 1e-1000;
select null::numeric % 0;
"), @"
    error: division by zero
      ╭▸ 
    2 │ select 1::numeric % 0;
      ╰╴       ━━━━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    3 │ select 1.5 % 0.0;
      ╰╴       ━━━━━━━━━
    ");
}

#[test]
fn numeric_division_by_zero() {
    assert_snapshot!(check("
select 1.5 / 0;
select 1 / 0.0;
select -1.5 / -0.0;
select 1.5 / 0e10;

select 1.5 / 1e-1000;
select null::numeric / 0;
select 1.5 / null;
select 1.5 / 2;
"), @"
    error: division by zero
      ╭▸ 
    2 │ select 1.5 / 0;
      ╰╴       ━━━━━━━
    error: division by zero
      ╭▸ 
    3 │ select 1 / 0.0;
      ╰╴       ━━━━━━━
    error: division by zero
      ╭▸ 
    4 │ select -1.5 / -0.0;
      ╰╴       ━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    5 │ select 1.5 / 0e10;
      ╰╴       ━━━━━━━━━━
    ");
}

#[test]
fn smallint_division_by_zero() {
    assert_snapshot!(check("
select 1::int2 / 0::int2;
select 1::int2 / 0;
select 1 / 0::int2;
select 1::int2 / 0::int8;
select 1::int8 / 0::int2;

select 1::int2 / 2::int2;
select null::int2 / 0::int2;
"), @"
    error: division by zero
      ╭▸ 
    2 │ select 1::int2 / 0::int2;
      ╰╴       ━━━━━━━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    3 │ select 1::int2 / 0;
      ╰╴       ━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    4 │ select 1 / 0::int2;
      ╰╴       ━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    5 │ select 1::int2 / 0::int8;
      ╰╴       ━━━━━━━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    6 │ select 1::int8 / 0::int2;
      ╰╴       ━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn bigint_division_by_zero() {
    assert_snapshot!(check("
select 1::int8 / 0;
select 1 / 0::int8;
select 1::int8 / 0::int8;

select 1::int8 / 2;
select null::int8 / 0;
"), @"
    error: division by zero
      ╭▸ 
    2 │ select 1::int8 / 0;
      ╰╴       ━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    3 │ select 1 / 0::int8;
      ╰╴       ━━━━━━━━━━━
    error: division by zero
      ╭▸ 
    4 │ select 1::int8 / 0::int8;
      ╰╴       ━━━━━━━━━━━━━━━━━
    ");
}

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
