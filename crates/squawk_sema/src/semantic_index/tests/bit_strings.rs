use insta::assert_snapshot;

use super::check;

#[test]
fn invalid_bit_string_digits() {
    assert_snapshot!(check(r#"
create table t (b bit(3), v varbit);

select '102'::bit(3), 'x1g'::bit(8), '1012'::varbit, 'b10é'::bit(3);

select * from t where b = '12' or v = 'xz';

select '101'::bit(2), '10'::bit(3), 'b101'::bit(3), 'XaF'::varbit, ''::varbit;
"#), @"
    error: invalid digit `2` in bit string
      ╭▸ 
    4 │ select '102'::bit(3), 'x1g'::bit(8), '1012'::varbit, 'b10é'::bit(3);
      ╰╴          ━
    error: invalid digit `g` in hexadecimal bit string
      ╭▸ 
    4 │ select '102'::bit(3), 'x1g'::bit(8), '1012'::varbit, 'b10é'::bit(3);
      ╰╴                         ━
    error: invalid digit `2` in bit string
      ╭▸ 
    4 │ select '102'::bit(3), 'x1g'::bit(8), '1012'::varbit, 'b10é'::bit(3);
      ╰╴                                         ━
    error: invalid digit `é` in bit string
      ╭▸ 
    4 │ select '102'::bit(3), 'x1g'::bit(8), '1012'::varbit, 'b10é'::bit(3);
      ╰╴                                                         ━
    error: invalid digit `2` in bit string
      ╭▸ 
    6 │ select * from t where b = '12' or v = 'xz';
      ╰╴                            ━
    error: invalid digit `z` in hexadecimal bit string
      ╭▸ 
    6 │ select * from t where b = '12' or v = 'xz';
      ╰╴                                        ━
    ");
}
