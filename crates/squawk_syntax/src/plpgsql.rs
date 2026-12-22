use squawk_rowan::GreenNode;

use crate::{
    SyntaxNode,
    ast::{self, AstNode},
    body::{Body, BodyLanguage},
    parsing, plpgsql_validation,
    syntax_error::SyntaxError,
};

pub type Plpgsql = Body<ast::Plpgsql>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlpgsqlReturns {
    Value,
    Void,
    EventTrigger,
    Set,
    OutParams,
    Procedure,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlpgsqlContext {
    pub returns: PlpgsqlReturns,
    pub params: Box<[String]>,
}

impl BodyLanguage for ast::Plpgsql {
    const LANGUAGE: &'static str = "plpgsql";

    type Context = PlpgsqlContext;

    fn parse_text(text: &str) -> (GreenNode, Vec<SyntaxError>) {
        parsing::parse_plpgsql_text(text)
    }

    fn validate(root: &SyntaxNode, context: &PlpgsqlContext, acc: &mut Vec<SyntaxError>) {
        plpgsql_validation::validate(root, context, acc);
    }
}

impl ast::CreateFunction {
    pub fn plpgsql(&self) -> Option<Plpgsql> {
        Plpgsql::from_options(&self.option_list()?, || self.plpgsql_context())
    }

    fn plpgsql_context(&self) -> PlpgsqlContext {
        let mut params = Vec::new();
        if let Some(param_list) = self.param_list() {
            collect_param_names(&param_list, &mut params);
        }
        if let Some(table_args) = self.ret_type().and_then(|ret| ret.return_table_arg_list()) {
            for arg in table_args.args() {
                if let Some(name) = arg.name() {
                    params.push(ast::normalize_name_node(name.syntax()).into_owned());
                }
            }
        }
        PlpgsqlContext {
            returns: self.plpgsql_returns(),
            params: params.into_boxed_slice(),
        }
    }

    fn plpgsql_returns(&self) -> PlpgsqlReturns {
        match self.ret_type() {
            Some(ret) if ret.table_token().is_some() => return PlpgsqlReturns::Set,
            Some(ret) => match ret.func_type() {
                Some(ast::FuncType::Type(ast::Type::SetofType(_))) => return PlpgsqlReturns::Set,
                Some(ast::FuncType::PercentType(percent)) if percent.setof_token().is_some() => {
                    return PlpgsqlReturns::Set;
                }
                Some(ast::FuncType::Type(ast::Type::PathType(path))) => {
                    if let Some(returns) = pg_catalog_returns(&path) {
                        return returns;
                    }
                }
                Some(ast::FuncType::Type(_) | ast::FuncType::PercentType(_)) | None => (),
            },
            None => (),
        }
        let has_out_params = self
            .param_list()
            .into_iter()
            .flat_map(|list| list.params())
            .any(|param| {
                matches!(
                    param.mode(),
                    Some(ast::ParamMode::ParamOut(_) | ast::ParamMode::ParamInOut(_))
                )
            });
        if has_out_params {
            PlpgsqlReturns::OutParams
        } else {
            PlpgsqlReturns::Value
        }
    }
}

fn pg_catalog_returns(path: &ast::PathType) -> Option<PlpgsqlReturns> {
    let path = path.path_ref()?;
    if let Some(qualifier) = path.qualifier()
        && qualifier
            .segment()
            .is_none_or(|segment| ast::normalize_name_node(segment.syntax()) != "pg_catalog")
    {
        return None;
    }
    let segment = path.segment()?;
    match ast::normalize_name_node(segment.syntax()).as_ref() {
        "void" => Some(PlpgsqlReturns::Void),
        "event_trigger" => Some(PlpgsqlReturns::EventTrigger),
        _ => None,
    }
}

fn collect_param_names(param_list: &ast::ParamList, out: &mut Vec<String>) {
    for param in param_list.params() {
        if let Some(name) = param.name() {
            out.push(ast::normalize_name_node(name.syntax()).into_owned());
        }
    }
}

impl ast::CreateProcedure {
    pub fn plpgsql(&self) -> Option<Plpgsql> {
        Plpgsql::from_options(&self.option_list()?, || {
            let mut params = Vec::new();
            if let Some(param_list) = self.param_list() {
                collect_param_names(&param_list, &mut params);
            }
            PlpgsqlContext {
                returns: PlpgsqlReturns::Procedure,
                params: params.into_boxed_slice(),
            }
        })
    }
}

impl ast::Do {
    pub fn plpgsql(&self) -> Option<Plpgsql> {
        if let Some(language) = self.do_language()
            && !ast::Plpgsql::is_language(language.language_name())
        {
            return None;
        }
        Some(Plpgsql::parse(
            self.body()?.decoded_value()?,
            PlpgsqlContext {
                returns: PlpgsqlReturns::Void,
                params: Box::default(),
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::*;
    use crate::SourceFile;
    use crate::ast::AstNode;
    use crate::test::render_errors;
    use insta::assert_snapshot;
    use squawk_rowan::{TextRange, TextSize};

    fn find(sql: &str) -> Option<Plpgsql> {
        let parse = SourceFile::parse(sql);
        assert!(parse.errors().is_empty(), "{:?}", parse.errors());

        parse.tree().syntax().descendants().find_map(|node| {
            ast::CreateFunction::cast(node.clone())
                .and_then(|it| it.plpgsql())
                .or_else(|| ast::CreateProcedure::cast(node.clone()).and_then(|it| it.plpgsql()))
                .or_else(|| ast::Do::cast(node.clone()).and_then(|it| it.plpgsql()))
        })
    }

    fn body(sql: &str) -> String {
        let body = find(sql).expect("no plpgsql body");

        let range = body.source_range(TextRange::up_to(TextSize::of(body.text())));
        let start = usize::from(range.start());
        let end = usize::from(range.end());

        let mut out = format!("{:#?}", body.syntax());
        writeln!(out, "---\nsource {range:?} {:?}", &sql[start..end]).unwrap();
        out.push_str(&render_errors(sql, &body.errors()));
        out
    }

    #[test]
    fn language_after_as() {
        assert_snapshot!(
            body("create function f() returns int as $$ begin null; end $$ language plpgsql;"),
            @r#"
        PLPGSQL@0..17
          WHITESPACE@0..1 " "
          PLPGSQL_BLOCK@1..16
            BEGIN_KW@1..6 "begin"
            WHITESPACE@6..7 " "
            PLPGSQL_BODY@7..12
              PLPGSQL_NULL_STMT@7..12
                NULL_KW@7..11 "null"
                SEMICOLON@11..12 ";"
            WHITESPACE@12..13 " "
            END_KW@13..16 "end"
          WHITESPACE@16..17 " "
        ---
        source 37..54 " begin null; end "
        "#
        );
    }

    #[test]
    fn language_before_as() {
        assert_snapshot!(
            body("create function f() returns int language plpgsql as $$ begin null; end $$;"),
            @r#"
        PLPGSQL@0..17
          WHITESPACE@0..1 " "
          PLPGSQL_BLOCK@1..16
            BEGIN_KW@1..6 "begin"
            WHITESPACE@6..7 " "
            PLPGSQL_BODY@7..12
              PLPGSQL_NULL_STMT@7..12
                NULL_KW@7..11 "null"
                SEMICOLON@11..12 ";"
            WHITESPACE@12..13 " "
            END_KW@13..16 "end"
          WHITESPACE@16..17 " "
        ---
        source 54..71 " begin null; end "
        "#
        );
    }

    #[test]
    fn other_language_is_not_a_body() {
        assert!(find("create function f() returns int as $$ select 1 $$ language sql;").is_none());
    }

    #[test]
    fn procedure() {
        assert_snapshot!(
            body("create procedure p() as $$ begin null; end $$ language plpgsql;"),
            @r#"
        PLPGSQL@0..17
          WHITESPACE@0..1 " "
          PLPGSQL_BLOCK@1..16
            BEGIN_KW@1..6 "begin"
            WHITESPACE@6..7 " "
            PLPGSQL_BODY@7..12
              PLPGSQL_NULL_STMT@7..12
                NULL_KW@7..11 "null"
                SEMICOLON@11..12 ";"
            WHITESPACE@12..13 " "
            END_KW@13..16 "end"
          WHITESPACE@16..17 " "
        ---
        source 26..43 " begin null; end "
        "#
        );
    }

    #[test]
    fn do_defaults_to_plpgsql() {
        assert_snapshot!(body("do $$ begin null; end $$;"), @r#"
        PLPGSQL@0..17
          WHITESPACE@0..1 " "
          PLPGSQL_BLOCK@1..16
            BEGIN_KW@1..6 "begin"
            WHITESPACE@6..7 " "
            PLPGSQL_BODY@7..12
              PLPGSQL_NULL_STMT@7..12
                NULL_KW@7..11 "null"
                SEMICOLON@11..12 ";"
            WHITESPACE@12..13 " "
            END_KW@13..16 "end"
          WHITESPACE@16..17 " "
        ---
        source 5..22 " begin null; end "
        "#
        );
    }

    #[test]
    fn do_with_other_language_is_not_a_body() {
        assert!(find("do language plpython3u $$ return 1 $$;").is_none());
    }

    #[test]
    fn escaped_body_maps_back_through_the_escapes() {
        assert_snapshot!(
            body(r"create function f() returns int as E'begin null; end\n' language plpgsql;"),
            @r#"
        PLPGSQL@0..16
          PLPGSQL_BLOCK@0..15
            BEGIN_KW@0..5 "begin"
            WHITESPACE@5..6 " "
            PLPGSQL_BODY@6..11
              PLPGSQL_NULL_STMT@6..11
                NULL_KW@6..10 "null"
                SEMICOLON@10..11 ";"
            WHITESPACE@11..12 " "
            END_KW@12..15 "end"
          WHITESPACE@15..16 "\n"
        ---
        source 37..54 "begin null; end\\n"
        "#
        );
    }

    #[test]
    fn unparsed_tokens_are_errors() {
        assert_snapshot!(body("do $$ begin null null; end $$;"), @r#"
        PLPGSQL@0..22
          WHITESPACE@0..1 " "
          PLPGSQL_BLOCK@1..21
            BEGIN_KW@1..6 "begin"
            WHITESPACE@6..7 " "
            PLPGSQL_BODY@7..17
              ERROR@7..17
                NULL_KW@7..11 "null"
                WHITESPACE@11..12 " "
                NULL_KW@12..16 "null"
                SEMICOLON@16..17 ";"
            WHITESPACE@17..18 " "
            END_KW@18..21 "end"
          WHITESPACE@21..22 " "
        ---
        source 5..27 " begin null null; end "
        error[syntax-error]: expected statement, found `null`
          ╭▸ 
        1 │ do $$ begin null null; end $$;
          ╰╴            ━
        "#);
    }

    #[test]
    fn errors_in_an_escaped_body_map_into_the_file() {
        assert_snapshot!(body(r"do E'begin\n null null;\n end';"), @r#"
        PLPGSQL@0..22
          PLPGSQL_BLOCK@0..22
            BEGIN_KW@0..5 "begin"
            WHITESPACE@5..7 "\n "
            PLPGSQL_BODY@7..17
              ERROR@7..17
                NULL_KW@7..11 "null"
                WHITESPACE@11..12 " "
                NULL_KW@12..16 "null"
                SEMICOLON@16..17 ";"
            WHITESPACE@17..19 "\n "
            END_KW@19..22 "end"
        ---
        source 5..29 "begin\\n null null;\\n end"
        error[syntax-error]: expected statement, found `null`
          ╭▸ 
        1 │ do E'begin\n null null;\n end';
          ╰╴             ━
        "#);
    }

    #[test]
    fn for_loop_allows_keyword_named_function_params() {
        let valid = [
            "create function f(info record) returns void language plpgsql as $$ begin for info in select 1 loop null; end loop; end; $$;",
            "create function f(info int) returns int language plpgsql as $$ begin for info in 1..3 loop null; end loop; return info; end; $$;",
            "create function f(out info int) language plpgsql as $$ begin for info in 1..3 loop null; end loop; end; $$;",
            "create function f(inout info int) language plpgsql as $$ begin for info in 1..3 loop null; end loop; end; $$;",
            "create function f(variadic info int[]) returns void language plpgsql as $$ begin for info in 1..3 loop null; end loop; end; $$;",
            "create function f() returns table (info int) language plpgsql as $$ begin for info in 1..3 loop return next; end loop; end; $$;",
            "create procedure p(info int) language plpgsql as $$ begin for info in 1..3 loop null; end loop; end; $$;",
        ];
        for sql in valid {
            let body = find(sql).expect("no plpgsql body");
            assert!(
                body.errors().is_empty(),
                "expected no errors for:\n{sql}\n{}",
                render_errors(sql, &body.errors())
            );
        }

        let invalid = "create function f(other int) returns void language plpgsql as $$ begin for info in 1..3 loop null; end loop; end; $$;";
        let errors = find(invalid).expect("no plpgsql body").errors();
        assert_snapshot!(render_errors(invalid, &errors), @"
        error[syntax-error]: expected loop variable, found keyword `info`
          ╭▸ 
        1 │ create function f(other int) returns void language plpgsql as $$ begin for info in 1..3 loop null; end loop; end; $$;
          ╰╴                                                                           ━━━━
        ");
    }
}
