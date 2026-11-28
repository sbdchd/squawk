use insta::assert_snapshot;

use super::hover;

#[track_caller]
fn hover_title(sql: &str) -> String {
    hover(sql)
        .split('\n')
        .next()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn sema_type_domain_common_type_with_unknown() {
    assert_snapshot!(hover_title("
create domain d as int;
select coalesce(1::d, null) x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create domain d as int;
select greatest(1::d, null) x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create domain d as int;
select array[1::d, null] x$0;
"), @"hover: column x int4[]");
    assert_snapshot!(hover_title("
create domain d as int;
select case when true then 1::d else null end x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create domain d as int;
select case when true then 1::d end x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create domain d as int;
select (select 1::d union all select null) x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create domain d as int;
select (values (1::d), (null)) x$0;
"), @"hover: column x int4");
    assert_snapshot!(hover_title("
create domain d as text;
select coalesce('x'::d, 'y') x$0;
"), @"hover: column x text");
    assert_snapshot!(hover_title("
create domain d as int;
select coalesce(1::d, 2::d) x$0;
"), @"hover: column x d");
}
