use insta::assert_snapshot;

use super::check;

#[test]
fn chr_nul() {
    assert_snapshot!(check("
select chr(0);
select chr(0::int);

select chr(1);
select chr(127);
select chr(128);
select chr(null::int);
select chr(a) from (values (0)) t (a);
"), @"
    error: invalid arguments to `chr`: NUL is not allowed in text
      ╭▸ 
    2 │ select chr(0);
      ╰╴           ━
    error: invalid arguments to `chr`: NUL is not allowed in text
      ╭▸ 
    3 │ select chr(0::int);
      ╰╴           ━━━━━━
    ");
}
