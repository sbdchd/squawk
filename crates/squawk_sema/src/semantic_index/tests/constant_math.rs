use insta::assert_snapshot;

use super::check;

#[test]
fn timestamp_from_nan() {
    assert_snapshot!(check("
select to_timestamp('NaN'::float8);

select to_timestamp(0);
select to_timestamp('Infinity'::float8);
select to_timestamp('-Infinity'::float8);
select to_timestamp(null::float8);
select to_timestamp('2020', 'YYYY');
"), @"
    error: invalid arguments to `to_timestamp`: timestamp input must not be NaN
      ╭▸ 
    2 │ select to_timestamp('NaN'::float8);
      ╰╴                    ━━━━━━━━━━━━━
    ");
}

#[test]
fn width_bucket_nan_bounds() {
    assert_snapshot!(check("
select width_bucket(1.0::float8, 'nan'::float8, 2, 5);
select width_bucket(1.0::float8, 0, 'NaN'::float8, 5);
select width_bucket(1::numeric, 'NaN'::numeric, 2, 5);

select width_bucket(1.0::float8, 0, 2, 5);
select width_bucket(null::float8, 'NaN'::float8, 2, 5);
select width_bucket(1.0::float8, 'NaN'::float8, 2, null::int);
"), @"
    error: invalid arguments to `width_bucket`: lower and upper bounds must not be NaN
      ╭▸ 
    2 │ select width_bucket(1.0::float8, 'nan'::float8, 2, 5);
      ╰╴                                 ━━━━━━━━━━━━━
    error: invalid arguments to `width_bucket`: lower and upper bounds must not be NaN
      ╭▸ 
    3 │ select width_bucket(1.0::float8, 0, 'NaN'::float8, 5);
      ╰╴                                    ━━━━━━━━━━━━━
    error: invalid arguments to `width_bucket`: lower and upper bounds must not be NaN
      ╭▸ 
    4 │ select width_bucket(1::numeric, 'NaN'::numeric, 2, 5);
      ╰╴                                ━━━━━━━━━━━━━━
    ");
}

#[test]
fn width_bucket_nonpositive_count() {
    assert_snapshot!(check("
select width_bucket(1, 1, 2, 0);
select width_bucket(1::numeric, 1, 2, -1);

select width_bucket(1, 1, 2, 1);
select width_bucket(null::numeric, 1, 2, 0);
select width_bucket(1, 1, 2, null::int);
"), @"
    error: invalid arguments to `width_bucket`: bucket count must be greater than zero
      ╭▸ 
    2 │ select width_bucket(1, 1, 2, 0);
      ╰╴                             ━
    error: invalid arguments to `width_bucket`: bucket count must be greater than zero
      ╭▸ 
    3 │ select width_bucket(1::numeric, 1, 2, -1);
      ╰╴                                      ━━
    ");
}

#[test]
fn width_bucket_equal_bounds() {
    assert_snapshot!(check("
select width_bucket(1, 1, 1, 1);
select width_bucket(1::numeric, 1.5, 1.50, 1);
select width_bucket(1, -0.0, 0.0, 1);

select width_bucket(1, 1, 2, 1);
select width_bucket(1::numeric, 1.000000000000000001, 1.000000000000000002, 1);
select width_bucket(1::numeric, -1, 1, 2);
select width_bucket(null::numeric, 1, 1, 1);
select width_bucket(1, 1, 1, null::int);
select width_bucket(1, array[1, 2]);
"), @"
    error: invalid arguments to `width_bucket`: lower and upper bounds must be different
      ╭▸ 
    2 │ select width_bucket(1, 1, 1, 1);
      ╰╴                          ━
    error: invalid arguments to `width_bucket`: lower and upper bounds must be different
      ╭▸ 
    3 │ select width_bucket(1::numeric, 1.5, 1.50, 1);
      ╰╴                                     ━━━━
    error: invalid arguments to `width_bucket`: lower and upper bounds must be different
      ╭▸ 
    4 │ select width_bucket(1, -0.0, 0.0, 1);
      ╰╴                             ━━━
    ");
}

#[test]
fn square_root_operator_domain() {
    assert_snapshot!(check("
select |/ -1;
select operator(pg_catalog.|/) (-2)::float8;

select |/ 0;
select |/ 1;
select |/ 'NaN'::float8;
select |/ null::float8;
select coalesce(1, |/ -1);
"), @"
    error: invalid arguments to `|/`: square root requires a nonnegative value
      ╭▸ 
    2 │ select |/ -1;
      ╰╴          ━━
    error: invalid arguments to `|/`: square root requires a nonnegative value
      ╭▸ 
    3 │ select operator(pg_catalog.|/) (-2)::float8;
      ╰╴                               ━━━━━━━━━━━━
    ");
}

#[test]
fn factorial_overflow() {
    assert_snapshot!(check("
select factorial(100000);
select factorial(32178);

select factorial(32177);
select factorial(20);
select factorial(null::int8);
"), @"
    error: numeric arithmetic result is out of range
      ╭▸ 
    2 │ select factorial(100000);
      ╰╴                 ━━━━━━
    error: numeric arithmetic result is out of range
      ╭▸ 
    3 │ select factorial(32178);
      ╰╴                 ━━━━━
    ");
}

#[test]
fn negative_factorial() {
    assert_snapshot!(check("
select factorial(-1);
select factorial((-2)::int8);

select factorial(0);
select factorial(1);
select factorial(null::int8);
select factorial(a) from (values (-1)) t (a);
"), @"
    error: invalid arguments to `factorial`: factorial requires a nonnegative integer
      ╭▸ 
    2 │ select factorial(-1);
      ╰╴                 ━━
    error: invalid arguments to `factorial`: factorial requires a nonnegative integer
      ╭▸ 
    3 │ select factorial((-2)::int8);
      ╰╴                 ━━━━━━━━━━
    ");
}

#[test]
fn acosh_domain() {
    assert_snapshot!(check("
select acosh(0);
select acosh(0.5);
select acosh(-1);

select acosh(1);
select acosh('Infinity'::float8);
select acosh('NaN'::float8);
select acosh(null::float8);
"), @"
    error: invalid arguments to `acosh`: value must be at least 1
      ╭▸ 
    2 │ select acosh(0);
      ╰╴             ━
    error: invalid arguments to `acosh`: value must be at least 1
      ╭▸ 
    3 │ select acosh(0.5);
      ╰╴             ━━━
    error: invalid arguments to `acosh`: value must be at least 1
      ╭▸ 
    4 │ select acosh(-1);
      ╰╴             ━━
    ");
}

#[test]
fn atanh_domain() {
    assert_snapshot!(check("
select atanh(2);
select atanh(-2);

select atanh(-1);
select atanh(1);
select atanh(0);
select atanh('NaN'::float8);
select atanh(null::float8);
"), @"
    error: invalid arguments to `atanh`: value must be between -1 and 1
      ╭▸ 
    2 │ select atanh(2);
      ╰╴             ━
    error: invalid arguments to `atanh`: value must be between -1 and 1
      ╭▸ 
    3 │ select atanh(-2);
      ╰╴             ━━
    ");
}

#[test]
fn asin_domain() {
    assert_snapshot!(check("
select asin(-2);
select asin(2);

select asin(-1);
select asin(1);
select asin('NaN'::float8);
select asin(null::float8);
"), @"
    error: invalid arguments to `asin`: value must be between -1 and 1
      ╭▸ 
    2 │ select asin(-2);
      ╰╴            ━━
    error: invalid arguments to `asin`: value must be between -1 and 1
      ╭▸ 
    3 │ select asin(2);
      ╰╴            ━
    ");
}

#[test]
fn acos_domain() {
    assert_snapshot!(check("
select acos(2);
select acos(-2);
select acos('Infinity'::float8);

select acos(-1);
select acos(1);
select acos('NaN'::float8);
select acos(null::float8);
"), @"
    error: invalid arguments to `acos`: value must be between -1 and 1
      ╭▸ 
    2 │ select acos(2);
      ╰╴            ━
    error: invalid arguments to `acos`: value must be between -1 and 1
      ╭▸ 
    3 │ select acos(-2);
      ╰╴            ━━
    error: invalid arguments to `acos`: value must be between -1 and 1
      ╭▸ 
    4 │ select acos('Infinity'::float8);
      ╰╴            ━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn logarithm_with_base_one() {
    assert_snapshot!(check("
select log(1, 10);
select log(1.0, 10);
select log(1::numeric, 10);

select log(2, 10);
select log(1.000000000000000001, 10);
select log(0.999999999999999999, 10);
select log(1, null::numeric);
select log(1, 'NaN'::numeric);
"), @"
    error: division by zero
      ╭▸ 
    2 │ select log(1, 10);
      ╰╴           ━
    error: division by zero
      ╭▸ 
    3 │ select log(1.0, 10);
      ╰╴           ━━━
    error: division by zero
      ╭▸ 
    4 │ select log(1::numeric, 10);
      ╰╴           ━━━━━━━━━━
    ");
}

#[test]
fn exponential_overflow() {
    assert_snapshot!(check("
select exp(100000);
select exp(1000::float8);

select exp(700);
select exp(100000::numeric);
select exp('Infinity'::float8);
select exp('NaN'::float8);
select exp(null::float8);
"), @"
    error: floating-point overflow
      ╭▸ 
    2 │ select exp(100000);
      ╰╴           ━━━━━━
    error: floating-point overflow
      ╭▸ 
    3 │ select exp(1000::float8);
      ╰╴           ━━━━━━━━━━━━
    ");
}

#[test]
fn floating_point_power_overflow() {
    assert_snapshot!(check("
select 10 ^ 1000;
select power(10::float8, 1000);

select 10 ^ 100;
select power(10::numeric, 1000);
select 'Infinity'::float8 ^ 2;
select 10::float8 ^ 'NaN'::float8;
"), @"
    error: floating-point overflow
      ╭▸ 
    2 │ select 10 ^ 1000;
      ╰╴       ━━━━━━━━━
    error: floating-point overflow
      ╭▸ 
    3 │ select power(10::float8, 1000);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn negative_power_of_zero() {
    assert_snapshot!(check("
select 0 ^ -1;
select power(0, -1);
select 0::float8 ^ '-Infinity'::float8;

select 0 ^ 0;
select 0 ^ 1;
select power(0::float8, 'NaN'::float8);
select null::numeric ^ -1;
"), @"
    error: invalid power expression: a negative exponent requires a nonzero base
      ╭▸ 
    2 │ select 0 ^ -1;
      ╰╴       ━━━━━━
    error: invalid power expression: a negative exponent requires a nonzero base
      ╭▸ 
    3 │ select power(0, -1);
      ╰╴       ━━━━━━━━━━━━
    error: invalid power expression: a negative exponent requires a nonzero base
      ╭▸ 
    4 │ select 0::float8 ^ '-Infinity'::float8;
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn fractional_exponent_operator() {
    assert_snapshot!(check("
select (-1) ^ 0.5;
select (-2)::float8 ^ 0.25;

select (-2) ^ 2;
select (-2) ^ 3;
select null::numeric ^ 0.5;
select (-1)::float8 ^ 'NaN'::float8;
"), @"
    error: invalid power expression: a fractional exponent requires a nonnegative base
      ╭▸ 
    2 │ select (-1) ^ 0.5;
      ╰╴       ━━━━━━━━━━
    error: invalid power expression: a fractional exponent requires a nonnegative base
      ╭▸ 
    3 │ select (-2)::float8 ^ 0.25;
      ╰╴       ━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn fractional_power_of_negative_constant() {
    assert_snapshot!(check("
select power(-1, 0.5);
select pow(-2, 0.25);
select power((-1)::float8, 0.5);

select power(-2, 2);
select power(-2, 3);
select power(null::numeric, 0.5);
select power((-1)::float8, 'NaN'::float8);
select power((-1)::float8, 'Infinity'::float8);
"), @"
    error: invalid power expression: a fractional exponent requires a nonnegative base
      ╭▸ 
    2 │ select power(-1, 0.5);
      ╰╴       ━━━━━━━━━━━━━━
    error: invalid power expression: a fractional exponent requires a nonnegative base
      ╭▸ 
    3 │ select pow(-2, 0.25);
      ╰╴       ━━━━━━━━━━━━━
    error: invalid power expression: a fractional exponent requires a nonnegative base
      ╭▸ 
    4 │ select power((-1)::float8, 0.5);
      ╰╴       ━━━━━━━━━━━━━━━━━━━━━━━━
    ");
}

#[test]
fn log10_domain() {
    assert_snapshot!(check("
select log10(-1);
select log10(0);
select log10((-1)::float8);

select log10(10);
select log10(null::numeric);
select log10('NaN'::float8);
"), @"
    error: invalid arguments to `log10`: logarithm requires a positive value
      ╭▸ 
    2 │ select log10(-1);
      ╰╴             ━━
    error: invalid arguments to `log10`: logarithm is undefined at zero
      ╭▸ 
    3 │ select log10(0);
      ╰╴             ━
    error: invalid arguments to `log10`: logarithm requires a positive value
      ╭▸ 
    4 │ select log10((-1)::float8);
      ╰╴             ━━━━━━━━━━━━
    ");
}

#[test]
fn common_logarithm_domain() {
    assert_snapshot!(check("
select log(0);
select log(0::float8);
select log(-1);

select log(10);
select log(null::numeric);
select log('NaN'::float8);
select log(2, 10);
"), @"
    error: invalid arguments to `log`: logarithm is undefined at zero
      ╭▸ 
    2 │ select log(0);
      ╰╴           ━
    error: invalid arguments to `log`: logarithm is undefined at zero
      ╭▸ 
    3 │ select log(0::float8);
      ╰╴           ━━━━━━━━━
    error: invalid arguments to `log`: logarithm requires a positive value
      ╭▸ 
    4 │ select log(-1);
      ╰╴           ━━
    ");
}

#[test]
fn natural_logarithm_of_negative_constant() {
    assert_snapshot!(check("
select ln(-1);
select ln((-1)::float8);
select ln('-Infinity'::float8);

select ln(0.1);
select ln(a) from (values (-1)) t (a);
select case when false then ln(-1) else 0 end;
"), @"
    error: invalid arguments to `ln`: logarithm requires a positive value
      ╭▸ 
    2 │ select ln(-1);
      ╰╴          ━━
    error: invalid arguments to `ln`: logarithm requires a positive value
      ╭▸ 
    3 │ select ln((-1)::float8);
      ╰╴          ━━━━━━━━━━━━
    error: invalid arguments to `ln`: logarithm requires a positive value
      ╭▸ 
    4 │ select ln('-Infinity'::float8);
      ╰╴          ━━━━━━━━━━━━━━━━━━━
    ");
}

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
