use crate::{
    Parser, SyntaxKind,
    generated::token_sets::{
        ALL_KEYWORDS, PLPGSQL_RESERVED_CONTEXTUAL_KEYWORDS, PLPGSQL_RESERVED_KEYWORDS,
        RESERVED_KEYWORDS, TYPE_FUNC_NAME_KEYWORDS,
    },
    grammar,
    syntax_kind::SyntaxKind::*,
    token_set::TokenSet,
};

pub(crate) fn plpgsql_entry_point(p: &mut Parser) {
    let m = p.start();
    while !p.at(EOF) && p.at(POUND) {
        comp_option(p);
    }
    let mut has_block = false;
    while !p.at(EOF) {
        if !at_block_start(p) {
            err_recover_stmt(p, "expected a block", at_block_start);
        } else if has_block {
            let m = p.start();
            p.error(format!("expected end of input, found {}", p.current()));
            opt_block(p);
            m.complete(p, ERROR);
        } else {
            opt_block(p);
            has_block = true;
        }
    }
    if !has_block {
        p.error("expected a block, found end of input");
    }
    m.complete(p, PLPGSQL);
}

fn comp_option(p: &mut Parser) {
    assert!(p.at(POUND));
    let m = p.start();
    p.bump(POUND);
    let kind = if p.at(OPTION_KW) {
        p.bump(OPTION_KW);
        expect_contextual_kw(p, DUMP_KW);
        PLPGSQL_COMP_OPTION_DUMP
    } else if p.at_contextual_kw(VARIABLE_CONFLICT_KW) {
        p.bump_remap(VARIABLE_CONFLICT_KW);
        variable_conflict_value(p);
        PLPGSQL_COMP_OPTION_VARIABLE_CONFLICT
    } else if p.at_contextual_kw(PRINT_STRICT_PARAMS_KW) {
        p.bump_remap(PRINT_STRICT_PARAMS_KW);
        option_value(p);
        PLPGSQL_COMP_OPTION_PRINT_STRICT_PARAMS
    } else {
        p.error("expected `option`, `print_strict_params`, or `variable_conflict`");
        ERROR
    };
    m.complete(p, kind);
}

const VARIABLE_CONFLICT_VALUES: [SyntaxKind; 3] = [ERROR_KW, USE_VARIABLE_KW, USE_COLUMN_KW];

fn variable_conflict_value(p: &mut Parser) {
    match VARIABLE_CONFLICT_VALUES
        .into_iter()
        .find(|&kw| at_maybe_contextual_kw(p, kw))
    {
        Some(kw) => bump_maybe_contextual_kw(p, kw),
        None => p.error("expected `error`, `use_variable`, or `use_column`"),
    }
}

fn option_value(p: &mut Parser) {
    if !at_name(p) {
        p.error(format!("expected an option value, found {}", p.current()));
        return;
    }
    name(p, PLPGSQL_OPTION_VALUE);
}

fn opt_block(p: &mut Parser) {
    if !at_block_start(p) {
        return;
    }
    let m = p.start();
    opt_label(p);
    opt_declare_section(p);
    p.expect(BEGIN_KW);
    body(p, BodyKind::Block);
    opt_exception_section(p);
    p.expect(END_KW);
    opt_label_name_ref(p);
    p.eat(SEMICOLON);
    m.complete(p, PLPGSQL_BLOCK);
}

// <<foo>>
fn opt_label(p: &mut Parser) {
    if !at_label(p) {
        return;
    }
    let m = p.start();
    p.bump(LESS_LESS);
    name(p, PLPGSQL_LABEL_NAME);
    p.bump(GREATER_GREATER);
    m.complete(p, PLPGSQL_LABEL);
}

fn opt_label_name_ref(p: &mut Parser) {
    if !at_name(p) {
        return;
    }
    name(p, PLPGSQL_LABEL_NAME_REF);
}

fn name(p: &mut Parser, kind: SyntaxKind) {
    assert!(at_name(p));
    let m = p.start();
    p.bump_any();
    m.complete(p, kind);
}

fn opt_declare_section(p: &mut Parser) {
    if !p.at(DECLARE_KW) {
        return;
    }
    let m = p.start();
    p.bump(DECLARE_KW);
    while !p.at(EOF) && !p.at(BEGIN_KW) {
        if p.at(DECLARE_KW) {
            p.bump(DECLARE_KW);
        } else if at_alias_decl(p) {
            alias_decl(p);
        } else if at_cursor_decl(p) {
            cursor_decl(p);
        } else if at_name(p) {
            var_decl(p);
        } else {
            err_recover_stmt(p, "expected a declaration", |p| p.at(BEGIN_KW));
        }
    }
    m.complete(p, PLPGSQL_DECLARE_SECTION);
}

fn var_decl(p: &mut Parser) {
    assert!(at_name(p));
    let m = p.start();
    name(p, PLPGSQL_VAR_NAME);
    if p.at_contextual_kw(CONSTANT_KW) {
        p.bump_remap(CONSTANT_KW);
    }
    decl_datatype(p);
    opt_collate(p);
    opt_not_null(p);
    opt_var_init(p);
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_VAR_DECL);
}

fn alias_decl(p: &mut Parser) {
    assert!(at_alias_decl(p));
    let m = p.start();
    name(p, PLPGSQL_VAR_NAME);
    p.bump_remap(ALIAS_KW);
    p.expect(FOR_KW);
    alias_target(p);
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_ALIAS_DECL);
}

fn alias_target(p: &mut Parser) {
    let m = p.start();
    if at_path(p).is_some() {
        path_name_ref(p);
    } else {
        p.error(format!("expected an alias target, found {}", p.current()));
    }
    m.complete(p, PLPGSQL_ALIAS_TARGET);
}

fn cursor_decl(p: &mut Parser) {
    assert!(at_cursor_decl(p));
    let m = p.start();
    name(p, PLPGSQL_VAR_NAME);
    grammar::opt_cursor_scroll(p);
    p.expect(CURSOR_KW);
    if p.at(L_PAREN) {
        cursor_arg_list(p);
    }
    if !p.eat(IS_KW) {
        p.expect(FOR_KW);
    }
    if grammar::stmt(p, &grammar::StmtRestrictions::default()).is_none() {
        p.error("expected a query");
    }
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_CURSOR_DECL);
}

fn cursor_arg_list(p: &mut Parser) {
    assert!(p.at(L_PAREN));
    let m = p.start();
    grammar::delimited(
        p,
        L_PAREN,
        R_PAREN,
        COMMA,
        grammar::ListItems::Required(grammar::ListItem::Argument),
        grammar::NAME_FIRST,
        opt_cursor_arg,
    );
    m.complete(p, PLPGSQL_CURSOR_ARG_LIST);
}

fn opt_cursor_arg(p: &mut Parser) -> bool {
    if !at_name(p) {
        return false;
    }
    let m = p.start();
    name(p, PLPGSQL_VAR_NAME);
    decl_datatype(p);
    m.complete(p, PLPGSQL_CURSOR_ARG);
    true
}

fn decl_datatype(p: &mut Parser) {
    if !at_percent_datatype(p) {
        grammar::setof_not_allowed(p);
        grammar::func_type(p);
        return;
    }
    let m = p.start();
    path_name_ref(p);
    let kind = if grammar::opt_percent_type(p).is_some() {
        PERCENT_TYPE
    } else {
        p.bump(PERCENT);
        p.bump_remap(ROWTYPE_KW);
        PLPGSQL_PERCENT_ROWTYPE
    };
    p.eat(ARRAY_KW);
    while !p.at(EOF) && grammar::opt_array_bound(p) {}
    m.complete(p, kind);
}

fn path_name_ref(p: &mut Parser) {
    assert!(at_path(p).is_some());
    let m = p.start();
    path_segment_ref(p);
    let mut path = m.complete(p, PATH_REF);
    while !p.at(EOF) && p.at(DOT) {
        let m = path.precede(p);
        p.bump(DOT);
        path_segment_ref(p);
        path = m.complete(p, PATH_REF);
    }
}

fn path_segment_ref(p: &mut Parser) {
    assert!(at_name(p));
    let m = p.start();
    let unicode_ident = p.at(IDENT);
    p.bump_any();
    if unicode_ident && p.eat(UESCAPE_KW) {
        p.expect(STRING);
    }
    m.complete(p, PATH_SEGMENT_REF);
}

fn opt_collate(p: &mut Parser) {
    if !p.at(COLLATE_KW) {
        return;
    }
    let m = p.start();
    p.bump(COLLATE_KW);
    if at_path(p).is_some() {
        let m = p.start();
        path_name_ref(p);
        m.complete(p, COLLATION_REF);
    } else {
        p.error(format!("expected a collation, found {}", p.current()));
    }
    m.complete(p, COLLATE);
}

fn opt_not_null(p: &mut Parser) {
    if !p.at(NOT_KW) {
        return;
    }
    let m = p.start();
    p.bump(NOT_KW);
    p.expect(NULL_KW);
    m.complete(p, PLPGSQL_NOT_NULL);
}

fn opt_var_init(p: &mut Parser) {
    if !p.at(COLON_EQ) && !p.at(EQ) && !p.at(DEFAULT_KW) {
        return;
    }
    let m = p.start();
    if !p.eat(COLON_EQ) && !p.eat(EQ) {
        p.bump(DEFAULT_KW);
    }
    expr_until_semi(p);
    m.complete(p, PLPGSQL_VAR_INIT);
}

fn opt_exception_section(p: &mut Parser) {
    if !at_exception_section(p) {
        return;
    }
    let m = p.start();
    p.bump_remap(EXCEPTION_KW);
    if !p.at(WHEN_KW) {
        p.error(format!("expected `when`, found {}", p.current()));
    }
    while !p.at(EOF) && p.at(WHEN_KW) {
        exception_handler(p);
    }
    m.complete(p, PLPGSQL_EXCEPTION_SECTION);
}

fn exception_handler(p: &mut Parser) {
    assert!(p.at(WHEN_KW));
    let m = p.start();
    p.bump(WHEN_KW);
    if !at_name(p) {
        p.error(format!("expected a condition name, found {}", p.current()));
    }
    grammar::separated(
        p,
        OR_KW,
        grammar::ListItem::Condition,
        grammar::NAME_FIRST,
        THEN_TERMINATOR,
        opt_condition,
    );
    p.expect(THEN_KW);
    body(p, BodyKind::ExceptionHandler);
    m.complete(p, PLPGSQL_EXCEPTION_HANDLER);
}

fn opt_condition(p: &mut Parser) -> bool {
    if !at_name(p) {
        return false;
    }
    let m = p.start();
    if p.at_contextual_kw(SQLSTATE_KW) {
        p.bump_remap(SQLSTATE_KW);
        p.expect(STRING);
    } else {
        p.bump_any();
    }
    m.complete(p, PLPGSQL_CONDITION);
    true
}

fn expr(p: &mut Parser) {
    if grammar::plpgsql_expr(p).is_none() {
        p.error("expected an expression");
    }
}

fn expr_until(p: &mut Parser, terminator: Option<(SyntaxKind, usize)>) {
    match terminator {
        None => expr(p),
        Some((_, 0)) => p.error("expected an expression"),
        Some((_, n)) => p.with_limit(n, expr),
    }
}

const RECOVERY_TERMINATORS: TokenSet =
    TokenSet::new(&[THEN_KW, WHEN_KW, USING_KW, ELSE_KW, END_KW, SEMICOLON]);

fn expr_until_ts(p: &mut Parser, stop: TokenSet, contextual_stop: TokenSet) {
    let terminator = top_level_terminator(p, stop, contextual_stop)
        .or_else(|| top_level_terminator(p, RECOVERY_TERMINATORS, contextual_stop));
    expr_until(p, terminator);
}

const BEFORE_ALIAS: TokenSet =
    TokenSet::new(&[IDENT, POSITIONAL_PARAM, R_PAREN, R_BRACK, END_KW, AS_KW])
        .union(grammar::LITERAL_FIRST);

// postgres does a similar thing to look ahead until it sees a loop token
fn top_level_terminator(
    p: &Parser,
    stop: TokenSet,
    contextual_stop: TokenSet,
) -> Option<(SyntaxKind, usize)> {
    let mut depth = 0i32;
    let mut case_depth = 0i32;
    let mut n = 0;
    while !p.nth_at(n, EOF) {
        match p.nth(n) {
            L_PAREN | L_BRACK => depth += 1,
            R_PAREN | R_BRACK if depth > 0 => depth -= 1,
            CASE_KW if depth == 0 && (n == 0 || !BEFORE_ALIAS.contains(p.nth(n - 1))) => {
                case_depth += 1;
            }
            END_KW if depth == 0 && case_depth > 0 => case_depth -= 1,
            kind if depth == 0 && case_depth == 0 && stop.contains(kind) => {
                return Some((kind, n));
            }
            _ if depth == 0 && case_depth == 0 && p.nth_at_contextual_ts(n, contextual_stop) => {
                return Some((p.nth_contextual_kind(n), n));
            }
            _ => (),
        }
        n += 1;
    }
    None
}

const SEMICOLON_TERMINATOR: TokenSet = TokenSet::new(&[SEMICOLON]);

fn expr_until_semi(p: &mut Parser) {
    expr_until_ts(p, SEMICOLON_TERMINATOR, TokenSet::EMPTY);
}

const THEN_TERMINATOR: TokenSet = TokenSet::new(&[THEN_KW]);

fn expr_until_then(p: &mut Parser) {
    expr_until_ts(p, THEN_TERMINATOR, TokenSet::EMPTY);
}

const WHEN_TERMINATOR: TokenSet = TokenSet::new(&[WHEN_KW]);

fn expr_until_when(p: &mut Parser) {
    expr_until_ts(p, WHEN_TERMINATOR, TokenSet::EMPTY);
}

const USING_TERMINATOR: TokenSet = TokenSet::new(&[USING_KW, SEMICOLON]);

fn expr_until_using(p: &mut Parser) {
    expr_until_ts(p, USING_TERMINATOR, TokenSet::EMPTY);
}

const INTO_OR_USING_TERMINATOR: TokenSet = TokenSet::new(&[INTO_KW, USING_KW, SEMICOLON]);

fn expr_until_into_or_using(p: &mut Parser) {
    expr_until_ts(p, INTO_OR_USING_TERMINATOR, TokenSet::EMPTY);
}

const LOOP_TERMINATOR: TokenSet = TokenSet::new(&[LOOP_KW]);

fn expr_until_loop(p: &mut Parser, extra_follow: TokenSet) {
    expr_until_ts(p, SEMICOLON_TERMINATOR.union(extra_follow), LOOP_TERMINATOR);
}

fn expr_until_loop_or_using(p: &mut Parser) {
    expr_until_ts(p, USING_TERMINATOR, LOOP_TERMINATOR);
}

const COMMA_TERMINATOR: TokenSet = TokenSet::new(&[COMMA, SEMICOLON]);

fn comma_expr(p: &mut Parser) {
    expr_until_ts(p, COMMA_TERMINATOR, TokenSet::EMPTY);
}

fn comma_expr_until_loop(p: &mut Parser) {
    expr_until_ts(p, COMMA_TERMINATOR, LOOP_TERMINATOR);
}

const COMMA_OR_USING_TERMINATOR: TokenSet = TokenSet::new(&[COMMA, SEMICOLON, USING_KW]);

fn comma_expr_until_using(p: &mut Parser) {
    expr_until_ts(p, COMMA_OR_USING_TERMINATOR, TokenSet::EMPTY);
}

#[derive(Clone, Copy, PartialEq)]
enum BodyKind {
    Block,
    ExceptionHandler,
    IfThen,
    IfElse,
    CaseWhen,
    CaseElse,
    Loop,
}

fn body(p: &mut Parser, kind: BodyKind) {
    let m = p.start();
    while !p.at(EOF) && !at_body_end(p, kind) {
        stmt(p, kind);
    }
    m.complete(p, PLPGSQL_BODY);
}

fn stmt(p: &mut Parser, kind: BodyKind) {
    if at_block_start(p) {
        opt_block(p);
    } else if at_loop_start(p) {
        loop_stmt(p);
    } else if at_assign_stmt(p) {
        assign_stmt(p);
    } else if at_exit_stmt(p) {
        exit_stmt(p);
    } else if p.at(CALL_KW) {
        call_stmt(p);
    } else if p.at(DO_KW) {
        do_stmt(p);
    } else if p.at_contextual_kw(PERFORM_KW) {
        perform_stmt(p);
    } else if p.at(RETURN_KW) {
        return_stmt(p);
    } else if p.at_contextual_kw(ASSERT_KW) {
        assert_stmt(p);
    } else if p.at_contextual_kw(RAISE_KW) {
        raise_stmt(p);
    } else if at_stmt_kw(p, GET_KW) {
        get_diag_stmt(p);
    } else if at_stmt_kw(p, FETCH_KW) {
        fetch_stmt(p);
    } else if at_stmt_kw(p, OPEN_KW) {
        open_stmt(p);
    } else if at_stmt_kw(p, MOVE_KW) {
        move_stmt(p);
    } else if at_stmt_kw(p, CLOSE_KW) {
        close_stmt(p);
    } else if at_stmt_kw(p, EXECUTE_KW) {
        dyn_execute_stmt(p);
    } else if at_transaction_stmt(p) {
        transaction_stmt(p);
    } else if p.at(CASE_KW) {
        case_stmt(p);
    } else if p.at(IF_KW) {
        if_stmt(p);
    } else if p.at(NULL_KW) && p.nth_at(1, SEMICOLON) {
        let m = p.start();
        p.bump(NULL_KW);
        p.bump(SEMICOLON);
        m.complete(p, PLPGSQL_NULL_STMT);
    } else if at_exec_sql_stmt(p) {
        exec_sql_stmt(p, kind);
    } else {
        err_recover_stmt(p, "expected a statement", |p| at_body_end(p, kind));
    }
}

fn exec_sql_stmt(p: &mut Parser, kind: BodyKind) {
    assert!(at_name(p));
    let m = p.start();
    // Another hack since postgres just looks for certain tokens and passes the
    // text in between to the sql parser.
    match exec_sql_end(p) {
        Some(n) => {
            p.with_limit(n, |p| {
                grammar::stmt(p, &grammar::StmtRestrictions::default());
            });
        }
        None => {
            grammar::stmt(p, &grammar::StmtRestrictions::default());
        }
    }
    if p.at(SEMICOLON) || at_body_end(p, kind) {
        p.expect(SEMICOLON);
    } else {
        let m = p.start();
        p.error(format!("expected `;`, found {}", p.current()));
        skip_to_stmt_end(p, |p| at_body_end(p, kind));
        m.complete(p, ERROR);
        p.eat(SEMICOLON);
    }
    m.complete(p, PLPGSQL_EXEC_SQL_STMT);
}

fn call_stmt(p: &mut Parser) {
    assert!(p.at(CALL_KW));
    let m = p.start();
    match grammar::stmt(p, &grammar::StmtRestrictions::default()).map(|x| x.kind()) {
        Some(CALL) => (),
        _ => {
            p.error("expected a `call` statement");
        }
    }
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_CALL_STMT);
}

fn do_stmt(p: &mut Parser) {
    assert!(p.at(DO_KW));
    let m = p.start();
    match grammar::stmt(p, &grammar::StmtRestrictions::default()).map(|x| x.kind()) {
        Some(DO) => (),
        _ => {
            p.error("expected a `do` statement");
        }
    }
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_DO_STMT);
}

fn perform_stmt(p: &mut Parser) {
    assert!(p.at_contextual_kw(PERFORM_KW));
    let m = p.start();
    match grammar::perform_select(p).kind() {
        SELECT | SELECT_INTO | COMPOUND_SELECT => (),
        _ => {
            p.error("expected a `select` statement");
        }
    }
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_PERFORM_STMT);
}

fn return_stmt(p: &mut Parser) {
    assert!(p.at(RETURN_KW));
    let m = p.start();
    p.bump(RETURN_KW);
    let composite = p.nth_at(1, DOT);
    let kind = if p.at(NEXT_KW) && !composite {
        p.bump(NEXT_KW);
        if !p.at(SEMICOLON) {
            expr_until_semi(p);
        }
        PLPGSQL_RETURN_NEXT_STMT
    } else if p.at_contextual_kw(QUERY_KW) && !composite && p.nth_at(1, EXECUTE_KW) {
        p.bump_remap(QUERY_KW);
        p.bump(EXECUTE_KW);
        expr_until_using(p);
        opt_using_clause(p, comma_expr);
        PLPGSQL_RETURN_QUERY_EXECUTE_STMT
    } else if p.at_contextual_kw(QUERY_KW) && !composite {
        p.bump_remap(QUERY_KW);
        if grammar::stmt(p, &grammar::StmtRestrictions::default()).is_none() {
            p.error("expected a query");
        }
        PLPGSQL_RETURN_QUERY_STMT
    } else if at_keyword_var(p) && p.nth_at(1, SEMICOLON) {
        name(p, PLPGSQL_VAR_NAME_REF);
        PLPGSQL_RETURN_STMT
    } else {
        if !p.at(SEMICOLON) {
            expr_until_semi(p);
        }
        PLPGSQL_RETURN_STMT
    };
    p.expect(SEMICOLON);
    m.complete(p, kind);
}

fn at_keyword_var(p: &Parser) -> bool {
    at_name(p)
        && p.at_ts(RESERVED_KEYWORDS.union(TYPE_FUNC_NAME_KEYWORDS))
        && !p.at_ts(grammar::LITERAL_FIRST.union(grammar::FUNC_KEYWORDS))
}

fn assert_stmt(p: &mut Parser) {
    assert!(p.at_contextual_kw(ASSERT_KW));
    let m = p.start();
    p.bump_remap(ASSERT_KW);
    comma_expr(p);
    if p.eat(COMMA) {
        expr_until_semi(p);
    }
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_ASSERT_STMT);
}

const USING_CLAUSE_FOLLOW: TokenSet = TokenSet::new(&[INTO_KW]);

fn opt_using_clause(p: &mut Parser, param: fn(&mut Parser)) {
    if !p.at(USING_KW) {
        return;
    }
    let m = p.start();
    p.bump(USING_KW);
    grammar::separated(
        p,
        COMMA,
        grammar::ListItem::Expr,
        TokenSet::EMPTY,
        USING_CLAUSE_FOLLOW,
        |p| {
            param(p);
            true
        },
    );
    m.complete(p, PLPGSQL_USING_CLAUSE);
}

fn raise_stmt(p: &mut Parser) {
    assert!(p.at_contextual_kw(RAISE_KW));
    let m = p.start();
    p.bump_remap(RAISE_KW);
    if !p.at(SEMICOLON) {
        opt_raise_level(p);
        if opt_raise_message(p) {
            while !p.at(EOF) && p.eat(COMMA) {
                comma_expr_until_using(p);
            }
        } else if !p.at(USING_KW) && !opt_condition(p) {
            p.error(format!("expected a condition name, found {}", p.current()));
        }
        opt_raise_using_clause(p);
    }
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_RAISE_STMT);
}

const RAISE_LEVELS: [SyntaxKind; 6] = [
    EXCEPTION_KW,
    WARNING_KW,
    NOTICE_KW,
    INFO_KW,
    LOG_KW,
    DEBUG_KW,
];

fn opt_raise_level(p: &mut Parser) {
    let Some(kw) = RAISE_LEVELS
        .into_iter()
        .find(|&kw| at_maybe_contextual_kw(p, kw))
    else {
        return;
    };
    let m = p.start();
    bump_maybe_contextual_kw(p, kw);
    m.complete(p, PLPGSQL_RAISE_LEVEL);
}

fn opt_raise_message(p: &mut Parser) -> bool {
    let Some(literal) = grammar::opt_string_literal(p) else {
        return false;
    };
    literal.precede(p).complete(p, PLPGSQL_RAISE_MESSAGE);
    true
}

fn opt_raise_using_clause(p: &mut Parser) {
    if !p.at(USING_KW) {
        return;
    }
    let m = p.start();
    p.bump(USING_KW);
    grammar::separated(
        p,
        COMMA,
        grammar::ListItem::Option,
        grammar::NAME_FIRST,
        TokenSet::EMPTY,
        |p| {
            raise_option(p);
            true
        },
    );
    m.complete(p, PLPGSQL_RAISE_USING_CLAUSE);
}

const RAISE_OPTIONS: [(SyntaxKind, SyntaxKind); 9] = [
    (ERRCODE_KW, PLPGSQL_RAISE_OPTION_ERRCODE),
    (MESSAGE_KW, PLPGSQL_RAISE_OPTION_MESSAGE),
    (DETAIL_KW, PLPGSQL_RAISE_OPTION_DETAIL),
    (HINT_KW, PLPGSQL_RAISE_OPTION_HINT),
    (COLUMN_KW, PLPGSQL_RAISE_OPTION_COLUMN),
    (CONSTRAINT_KW, PLPGSQL_RAISE_OPTION_CONSTRAINT),
    (DATATYPE_KW, PLPGSQL_RAISE_OPTION_DATATYPE),
    (TABLE_KW, PLPGSQL_RAISE_OPTION_TABLE),
    (SCHEMA_KW, PLPGSQL_RAISE_OPTION_SCHEMA),
];

fn raise_option(p: &mut Parser) {
    let m = p.start();
    let kind = match RAISE_OPTIONS
        .into_iter()
        .find(|&(kw, _)| at_maybe_contextual_kw(p, kw))
    {
        Some((kw, kind)) => {
            bump_maybe_contextual_kw(p, kw);
            kind
        }
        None => {
            p.error("unrecognized `raise` statement option");
            ERROR
        }
    };
    if !p.eat(COLON_EQ) {
        p.expect(EQ);
    }
    comma_expr(p);
    m.complete(p, kind);
}

fn transaction_stmt(p: &mut Parser) {
    assert!(at_transaction_stmt(p));
    let m = p.start();
    let kind = if p.eat(COMMIT_KW) {
        PLPGSQL_COMMIT_STMT
    } else {
        p.bump(ROLLBACK_KW);
        PLPGSQL_ROLLBACK_STMT
    };
    grammar::opt_chain_clause(p);
    p.expect(SEMICOLON);
    m.complete(p, kind);
}

fn get_diag_stmt(p: &mut Parser) {
    assert!(at_stmt_kw(p, GET_KW));
    let m = p.start();
    p.bump_remap(GET_KW);
    opt_diag_area(p);
    expect_contextual_kw(p, DIAGNOSTICS_KW);
    diag_item_list(p);
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_GET_DIAG_STMT);
}

fn opt_diag_area(p: &mut Parser) {
    if !p.at(CURRENT_KW) && !p.at_contextual_kw(STACKED_KW) {
        return;
    }
    let m = p.start();
    if !p.eat(CURRENT_KW) {
        p.bump_remap(STACKED_KW);
    }
    m.complete(p, PLPGSQL_DIAG_AREA);
}

fn diag_item_list(p: &mut Parser) {
    let m = p.start();
    if !at_name(p) {
        p.error(format!(
            "expected a diagnostics target, found {}",
            p.current()
        ));
    }
    grammar::separated(
        p,
        COMMA,
        grammar::ListItem::DiagItem,
        grammar::NAME_FIRST,
        TokenSet::EMPTY,
        opt_diag_item,
    );
    m.complete(p, PLPGSQL_DIAG_ITEM_LIST);
}

fn opt_diag_item(p: &mut Parser) -> bool {
    if !at_name(p) {
        return false;
    }
    let m = p.start();
    scalar_target(p, PLPGSQL_DIAG_TARGET);
    if !p.eat(COLON_EQ) {
        p.expect(EQ);
    }
    diag_kind(p);
    m.complete(p, PLPGSQL_DIAG_ITEM);
    true
}

fn scalar_target(p: &mut Parser, kind: SyntaxKind) {
    assert!(at_name(p));
    let m = p.start();
    name(p, PLPGSQL_VAR_NAME_REF);
    while !p.at(EOF) && p.at(DOT) {
        grammar::field_accessor(p);
    }
    if p.at(L_BRACK) {
        let m = p.start();
        p.error("subscript not allowed");
        grammar::accessors(p);
        m.complete(p, ERROR);
    }
    m.complete(p, kind);
}

const DIAG_ITEM_KINDS: [SyntaxKind; 13] = [
    ROW_COUNT_KW,
    PG_ROUTINE_OID_KW,
    PG_CONTEXT_KW,
    PG_EXCEPTION_DETAIL_KW,
    PG_EXCEPTION_HINT_KW,
    PG_EXCEPTION_CONTEXT_KW,
    COLUMN_NAME_KW,
    CONSTRAINT_NAME_KW,
    PG_DATATYPE_NAME_KW,
    MESSAGE_TEXT_KW,
    TABLE_NAME_KW,
    SCHEMA_NAME_KW,
    RETURNED_SQLSTATE_KW,
];

fn diag_kind(p: &mut Parser) {
    let m = p.start();
    match DIAG_ITEM_KINDS
        .into_iter()
        .find(|&kw| p.at_contextual_kw(kw))
    {
        Some(kw) => p.bump_remap(kw),
        None => {
            p.error("unrecognized `get diagnostics` item");
            if at_name(p) {
                p.bump_any();
            }
        }
    }
    m.complete(p, PLPGSQL_DIAG_KIND);
}

fn open_stmt(p: &mut Parser) {
    assert!(at_stmt_kw(p, OPEN_KW));
    let m = p.start();
    p.bump_remap(OPEN_KW);
    cursor_variable_ref(p);
    if p.at(L_PAREN) {
        grammar::arg_list(p);
    }
    grammar::opt_cursor_scroll(p);
    if p.at(FOR_KW) {
        let m = p.start();
        p.bump(FOR_KW);
        let kind = if p.eat(EXECUTE_KW) {
            expr_until_using(p);
            opt_using_clause(p, comma_expr);
            PLPGSQL_OPEN_EXECUTE
        } else {
            if grammar::stmt(p, &grammar::StmtRestrictions::default()).is_none() {
                p.error("expected a query");
            }
            PLPGSQL_OPEN_QUERY
        };
        m.complete(p, kind);
    }
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_OPEN_STMT);
}

fn fetch_stmt(p: &mut Parser) {
    assert!(at_stmt_kw(p, FETCH_KW));
    let m = p.start();
    p.bump(FETCH_KW);
    fetch_direction(p);
    cursor_variable_ref(p);
    into_clause(p);
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_FETCH_STMT);
}

fn move_stmt(p: &mut Parser) {
    assert!(at_stmt_kw(p, MOVE_KW));
    let m = p.start();
    p.bump(MOVE_KW);
    fetch_direction(p);
    cursor_variable_ref(p);
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_MOVE_STMT);
}

const FETCH_COUNT_FOLLOW: TokenSet = TokenSet::new(&[FROM_KW, IN_KW, SEMICOLON, EOF]);

fn fetch_direction(p: &mut Parser) {
    let mut direction = grammar::opt_direction(p, grammar::DirectionCount::Expr);
    if !direction && !at_name(p) && !p.at_ts(FETCH_COUNT_FOLLOW) {
        grammar::direction_count(p, grammar::DirectionCount::Expr);
        direction = true;
    }
    let from_or_in = p.eat(FROM_KW) || p.eat(IN_KW);
    if direction && !from_or_in {
        p.error("expected `from` or `in`");
    }
}

fn close_stmt(p: &mut Parser) {
    assert!(at_stmt_kw(p, CLOSE_KW));
    let m = p.start();
    p.bump(CLOSE_KW);
    cursor_variable_ref(p);
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_CLOSE_STMT);
}

fn cursor_variable_ref(p: &mut Parser) {
    if !at_name(p) {
        p.error(format!("expected a cursor variable, found {}", p.current()));
        return;
    }
    name(p, PLPGSQL_CURSOR_VARIABLE_REF);
    if p.at(DOT) || p.at(L_BRACK) {
        let m = p.start();
        p.error("a cursor variable must be a simple variable");
        grammar::accessors(p);
        m.complete(p, ERROR);
    }
}

fn dyn_execute_stmt(p: &mut Parser) {
    assert!(at_stmt_kw(p, EXECUTE_KW));
    let m = p.start();
    p.bump(EXECUTE_KW);
    expr_until_into_or_using(p);
    let mut into = false;
    let mut using = false;
    while !p.at(EOF) {
        if !into && p.at(INTO_KW) {
            into = true;
            into_clause(p);
        } else if !using && p.at(USING_KW) {
            using = true;
            opt_using_clause(p, comma_expr);
        } else {
            break;
        }
    }
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_DYN_EXECUTE_STMT);
}

fn into_clause(p: &mut Parser) {
    if !p.at(INTO_KW) {
        p.error(format!("expected `into`, found {}", p.current()));
        return;
    }
    let m = p.start();
    p.bump(INTO_KW);
    p.eat(STRICT_KW);
    into_target_list(p);
    m.complete(p, PLPGSQL_INTO_CLAUSE);
}

const INTO_TARGET_FOLLOW: TokenSet = TokenSet::new(&[USING_KW]);

fn into_target_list(p: &mut Parser) {
    let m = p.start();
    if !at_name(p) {
        p.error(format!("expected an `into` target, found {}", p.current()));
    }
    grammar::separated(
        p,
        COMMA,
        grammar::ListItem::Target,
        grammar::NAME_FIRST,
        INTO_TARGET_FOLLOW,
        opt_into_target,
    );
    m.complete(p, PLPGSQL_INTO_TARGET_LIST);
}

fn opt_into_target(p: &mut Parser) -> bool {
    if !at_name(p) {
        return false;
    }
    scalar_target(p, PLPGSQL_INTO_TARGET);
    true
}

fn assign_stmt(p: &mut Parser) {
    assert!(at_assign_stmt(p));
    let m = p.start();
    assign_target(p);
    if !p.eat(COLON_EQ) {
        p.expect(EQ);
    }
    expr_until_semi(p);
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_ASSIGN_STMT);
}

fn assign_target(p: &mut Parser) {
    assert!(at_assign_target(p));
    let m = p.start();
    name(p, PLPGSQL_VAR_NAME_REF);
    grammar::accessors(p);
    m.complete(p, PLPGSQL_ASSIGN_TARGET);
}

fn if_stmt(p: &mut Parser) {
    assert!(p.at(IF_KW));
    let m = p.start();
    p.bump(IF_KW);
    expr_until_then(p);
    p.expect(THEN_KW);
    body(p, BodyKind::IfThen);
    while !p.at(EOF) && opt_elsif_clause(p) {}
    opt_else_clause(p, BodyKind::IfElse);
    p.expect(END_KW);
    p.expect(IF_KW);
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_IF_STMT);
}

fn opt_elsif_clause(p: &mut Parser) -> bool {
    if !at_elsif(p) {
        return false;
    }
    let m = p.start();
    if p.at_contextual_kw(ELSEIF_KW) {
        p.bump_remap(ELSEIF_KW);
    } else {
        p.bump_remap(ELSIF_KW);
    }
    expr_until_then(p);
    p.expect(THEN_KW);
    body(p, BodyKind::IfThen);
    m.complete(p, PLPGSQL_ELSIF_CLAUSE);
    true
}

fn opt_else_clause(p: &mut Parser, kind: BodyKind) {
    if !p.at(ELSE_KW) {
        return;
    }
    let m = p.start();
    p.bump(ELSE_KW);
    body(p, kind);
    m.complete(p, PLPGSQL_ELSE_CLAUSE);
}

fn case_stmt(p: &mut Parser) {
    assert!(p.at(CASE_KW));
    let m = p.start();
    p.bump(CASE_KW);
    if !p.at(WHEN_KW) {
        expr_until_when(p);
        if !p.at(WHEN_KW) {
            p.error("expected `when`");
        }
    }
    while !p.at(EOF) && p.at(WHEN_KW) {
        case_when(p);
    }
    opt_else_clause(p, BodyKind::CaseElse);
    p.expect(END_KW);
    p.expect(CASE_KW);
    p.expect(SEMICOLON);
    m.complete(p, PLPGSQL_CASE_STMT);
}

fn case_when(p: &mut Parser) {
    assert!(p.at(WHEN_KW));
    let m = p.start();
    p.bump(WHEN_KW);
    expr_until_then(p);
    p.expect(THEN_KW);
    body(p, BodyKind::CaseWhen);
    m.complete(p, PLPGSQL_CASE_WHEN);
}

fn loop_stmt(p: &mut Parser) {
    assert!(at_loop_start(p));
    let m = p.start();
    opt_label(p);
    let kind = if p.at_contextual_kw(WHILE_KW) {
        p.bump_remap(WHILE_KW);
        expr_until_loop(p, TokenSet::EMPTY);
        PLPGSQL_WHILE_STMT
    } else if p.at(FOR_KW) {
        for_head(p)
    } else if p.at_contextual_kw(FOREACH_KW) {
        foreach_head(p)
    } else {
        PLPGSQL_LOOP_STMT
    };
    expect_contextual_kw(p, LOOP_KW);
    body(p, BodyKind::Loop);
    p.expect(END_KW);
    expect_contextual_kw(p, LOOP_KW);
    opt_label_name_ref(p);
    p.expect(SEMICOLON);
    m.complete(p, kind);
}

const DOT_DOT_TERMINATOR: TokenSet = TokenSet::new(&[DOT_DOT, SEMICOLON]);

fn for_head(p: &mut Parser) -> SyntaxKind {
    assert!(p.at(FOR_KW));
    p.bump(FOR_KW);
    for_variable_list(p);
    p.expect(IN_KW);
    if p.eat(EXECUTE_KW) {
        expr_until_loop_or_using(p);
        opt_using_clause(p, comma_expr_until_loop);
        return PLPGSQL_FOR_DYN_STMT;
    }
    if at_for_cursor(p) {
        cursor_variable_ref(p);
        if p.at(L_PAREN) {
            grammar::arg_list(p);
        }
        return PLPGSQL_FOR_CURSOR_STMT;
    }
    if at_for_reverse(p) {
        p.bump_remap(REVERSE_KW);
    }
    match top_level_terminator(p, DOT_DOT_TERMINATOR, LOOP_TERMINATOR) {
        Some((DOT_DOT, _)) => {
            for_range(p);
            PLPGSQL_FOR_I_STMT
        }
        terminator => {
            for_query(p, terminator);
            PLPGSQL_FOR_QUERY_STMT
        }
    }
}

fn foreach_head(p: &mut Parser) -> SyntaxKind {
    assert!(p.at_contextual_kw(FOREACH_KW));
    p.bump_remap(FOREACH_KW);
    for_variable_list(p);
    opt_foreach_slice(p);
    p.expect(IN_KW);
    p.expect(ARRAY_KW);
    expr_until_loop(p, TokenSet::EMPTY);
    PLPGSQL_FOR_EACH_STMT
}

fn opt_foreach_slice(p: &mut Parser) {
    if !p.at_contextual_kw(SLICE_KW) {
        return;
    }
    let m = p.start();
    p.bump_remap(SLICE_KW);
    if grammar::opt_uint_literal(p).is_none() {
        let m = p.start();
        p.error("expected unsigned integer literal");
        if !p.at(IN_KW) {
            p.bump_any();
        }
        m.complete(p, ERROR);
    }
    m.complete(p, PLPGSQL_FOR_EACH_SLICE);
}

fn for_query(p: &mut Parser, terminator: Option<(SyntaxKind, usize)>) {
    match terminator {
        Some((SEMICOLON, _)) | None => {
            grammar::stmt(p, &grammar::StmtRestrictions::default());
        }
        Some((_, 0)) => p.error("expected a query"),
        Some((_, n)) => {
            p.with_limit(n, |p| {
                grammar::stmt(p, &grammar::StmtRestrictions::default());
            });
        }
    }
}

const FOR_VARIABLE_FOLLOW: TokenSet = TokenSet::new(&[IN_KW]);

fn for_variable_list(p: &mut Parser) {
    if !at_name(p) {
        p.error(format!("expected a loop variable, found {}", p.current()));
    }
    grammar::separated(
        p,
        COMMA,
        grammar::ListItem::Var,
        TokenSet::EMPTY,
        FOR_VARIABLE_FOLLOW,
        opt_for_variable,
    );
}

fn opt_for_variable(p: &mut Parser) -> bool {
    if !at_name(p) {
        return false;
    }
    scalar_target(p, PLPGSQL_FOR_VARIABLE);
    true
}

const BY_TERMINATOR: TokenSet = TokenSet::new(&[BY_KW, SEMICOLON]);

fn for_range(p: &mut Parser) {
    let m = p.start();
    expr_until_loop(p, DOT_DOT_TERMINATOR);
    p.expect(DOT_DOT);
    expr_until_loop(p, BY_TERMINATOR);
    if p.eat(BY_KW) {
        expr_until_loop(p, TokenSet::EMPTY);
    }
    m.complete(p, PLPGSQL_FOR_RANGE);
}

fn exit_stmt(p: &mut Parser) {
    assert!(at_exit_stmt(p));
    let m = p.start();
    let kind = if p.eat(CONTINUE_KW) {
        PLPGSQL_CONTINUE_STMT
    } else {
        p.bump_remap(EXIT_KW);
        PLPGSQL_EXIT_STMT
    };
    opt_label_name_ref(p);
    opt_exit_when(p);
    p.expect(SEMICOLON);
    m.complete(p, kind);
}

fn opt_exit_when(p: &mut Parser) {
    if !p.at(WHEN_KW) {
        return;
    }
    let m = p.start();
    p.bump(WHEN_KW);
    expr_until_semi(p);
    m.complete(p, PLPGSQL_EXIT_WHEN);
}

fn at_alias_decl(p: &Parser) -> bool {
    at_name(p) && p.nth_at_contextual_kw(1, ALIAS_KW)
}

fn at_cursor_decl(p: &Parser) -> bool {
    at_name(p) && (p.nth_at(1, CURSOR_KW) || p.nth_at(1, SCROLL_KW) || p.nth_at(1, NO_KW))
}

fn at_percent_datatype(p: &Parser) -> bool {
    let Some(n) = at_path(p) else {
        return false;
    };
    p.nth_at(n, PERCENT) && (p.nth_at(n + 1, TYPE_KW) || p.nth_at_contextual_kw(n + 1, ROWTYPE_KW))
}

fn at_path(p: &Parser) -> Option<usize> {
    let mut n = 0;
    while !p.nth_at(n, EOF) && nth_at_name(p, n) {
        let unicode_ident = p.nth_at(n, IDENT);
        n += 1;
        if unicode_ident && p.nth_at(n, UESCAPE_KW) && p.nth_at(n + 1, STRING) {
            n += 2;
        }
        if !p.nth_at(n, DOT) {
            return Some(n);
        }
        n += 1;
    }
    None
}

const BLOCK_FIRST: TokenSet = TokenSet::new(&[BEGIN_KW, DECLARE_KW]);

fn at_block_start(p: &Parser) -> bool {
    p.at_ts(BLOCK_FIRST) || at_block_label(p)
}

fn at_block_label(p: &Parser) -> bool {
    label_end(p).is_some_and(|n| p.nth_at_ts(n, BLOCK_FIRST))
}

fn at_label(p: &Parser) -> bool {
    label_end(p).is_some()
}

// `<<` and `>>` are composite tokens that each take up two lookahead slots
fn label_end(p: &Parser) -> Option<usize> {
    (p.at(LESS_LESS) && nth_at_name(p, 2) && p.nth_at(3, GREATER_GREATER)).then_some(5)
}

fn at_loop_start(p: &Parser) -> bool {
    at_loop_kw(p, 0) || label_end(p).is_some_and(|n| at_loop_kw(p, n))
}

fn at_loop_kw(p: &Parser, n: usize) -> bool {
    p.nth_at_contextual_kw(n, LOOP_KW)
        || p.nth_at_contextual_kw(n, WHILE_KW)
        || p.nth_at_contextual_kw(n, FOREACH_KW)
        || p.nth_at(n, FOR_KW)
}

const NOT_A_CURSOR_NAME: TokenSet = TokenSet::new(&[SELECT_KW, VALUES_KW]);

fn at_for_cursor(p: &Parser) -> bool {
    if !at_name(p) || p.at_ts(NOT_A_CURSOR_NAME) {
        return false;
    }
    let Some(n) = cursor_args_end(p) else {
        return false;
    };
    p.nth_at_contextual_kw(n, LOOP_KW)
}

fn cursor_args_end(p: &Parser) -> Option<usize> {
    let mut n = 1;
    if !p.nth_at(n, L_PAREN) {
        return Some(n);
    }
    let mut depth = 0i32;
    while !p.nth_at(n, EOF) && !p.nth_at(n, SEMICOLON) {
        match p.nth(n) {
            L_PAREN => depth += 1,
            R_PAREN => {
                depth -= 1;
                if depth == 0 {
                    return Some(n + 1);
                }
            }
            _ => (),
        }
        n += 1;
    }
    None
}

fn at_for_reverse(p: &Parser) -> bool {
    p.at_contextual_kw(REVERSE_KW) && !p.nth_at(1, DOT)
}

fn at_exec_sql_stmt(p: &Parser) -> bool {
    if !at_name(p) || at_assign_op(p) {
        return false;
    }
    if p.at(IMPORT_KW) {
        return true;
    }
    let end = exec_sql_end(p).unwrap_or(usize::MAX);
    let mut paren = 0i32;
    let mut prev = EOF;
    let mut n = 0;
    while n < end && !p.nth_at(n, EOF) {
        let kind = p.nth(n);
        match kind {
            L_PAREN => paren += 1,
            R_PAREN => paren -= 1,
            INTO_KW if paren == 0 && prev != INSERT_KW && prev != MERGE_KW => return false,
            _ => (),
        }
        prev = kind;
        n += 1;
    }
    true
}

fn exec_sql_end(p: &Parser) -> Option<usize> {
    let routine = at_create_routine(p);
    let mut paren = 0i32;
    let mut begin = 0i32;
    let mut n = 0;
    while !p.nth_at(n, EOF) {
        match p.nth(n) {
            L_PAREN => paren += 1,
            R_PAREN => paren -= 1,
            BEGIN_KW | CASE_KW if routine && paren == 0 => begin += 1,
            END_KW if routine && paren == 0 && begin > 0 => begin -= 1,
            SEMICOLON if paren == 0 && begin == 0 => return Some(n),
            _ => (),
        }
        n += 1;
    }
    None
}

fn at_create_routine(p: &Parser) -> bool {
    match (p.nth(0), p.nth(1)) {
        (CREATE_KW, FUNCTION_KW | PROCEDURE_KW) => true,
        (CREATE_KW, OR_KW) => {
            p.nth_at(2, REPLACE_KW) && (p.nth_at(3, FUNCTION_KW) || p.nth_at(3, PROCEDURE_KW))
        }
        _ => false,
    }
}

fn at_assign_stmt(p: &Parser) -> bool {
    at_assign_target(p) && at_assign_op(p)
}

fn at_assign_op(p: &Parser) -> bool {
    p.nth_at(1, COLON_EQ) || p.nth_at(1, EQ) || p.nth_at(1, L_BRACK) || p.nth_at(1, DOT)
}

fn at_assign_target(p: &Parser) -> bool {
    at_name(p) && (p.at_ts(grammar::NAME_FIRST) || p.at(POSITIONAL_PARAM))
}

fn at_stmt_kw(p: &Parser, kw: SyntaxKind) -> bool {
    at_maybe_contextual_kw(p, kw) && !p.nth_at(1, DOT)
}

fn at_transaction_stmt(p: &Parser) -> bool {
    p.at(COMMIT_KW) || p.at(ROLLBACK_KW)
}

fn at_exit_stmt(p: &Parser) -> bool {
    p.at(CONTINUE_KW) || p.at_contextual_kw(EXIT_KW)
}

fn at_name(p: &Parser) -> bool {
    nth_at_name(p, 0)
}

fn nth_at_name(p: &Parser, n: usize) -> bool {
    if p.nth_at(n, IDENT) {
        return !p.nth_at_contextual_ts(n, PLPGSQL_RESERVED_CONTEXTUAL_KEYWORDS);
    }
    if p.nth_at(n, POSITIONAL_PARAM) {
        return true;
    }
    p.nth_at_ts(n, ALL_KEYWORDS) && !p.nth_at_ts(n, PLPGSQL_RESERVED_KEYWORDS)
}

fn at_maybe_contextual_kw(p: &Parser, kw: SyntaxKind) -> bool {
    p.at(kw) || p.at_contextual_kw(kw)
}

fn bump_maybe_contextual_kw(p: &mut Parser, kw: SyntaxKind) {
    if p.at(kw) {
        p.bump(kw);
    } else {
        p.bump_remap(kw);
    }
}

fn expect_contextual_kw(p: &mut Parser, kw: SyntaxKind) {
    if p.at_contextual_kw(kw) {
        p.bump_remap(kw);
    } else {
        p.error(format!("expected {kw}"));
    }
}

fn at_elsif(p: &Parser) -> bool {
    p.at_contextual_kw(ELSIF_KW) || p.at_contextual_kw(ELSEIF_KW)
}

fn at_body_end(p: &Parser, kind: BodyKind) -> bool {
    if at_block_end(p) {
        return true;
    }
    match kind {
        BodyKind::Block => at_exception_section(p),
        BodyKind::ExceptionHandler => at_exception_section(p) || p.at(WHEN_KW),
        BodyKind::IfThen => at_end_if(p) || p.at(ELSE_KW) || at_elsif(p),
        BodyKind::IfElse => at_end_if(p),
        BodyKind::CaseWhen => at_end_case(p) || p.at(WHEN_KW) || p.at(ELSE_KW),
        BodyKind::CaseElse => at_end_case(p),
        BodyKind::Loop => at_end_loop(p),
    }
}

fn at_exception_section(p: &Parser) -> bool {
    p.at_contextual_kw(EXCEPTION_KW) && !at_assign_op(p)
}

fn at_end_if(p: &Parser) -> bool {
    p.at(END_KW) && p.nth_at(1, IF_KW)
}

fn at_end_case(p: &Parser) -> bool {
    p.at(END_KW) && p.nth_at(1, CASE_KW)
}

fn at_end_loop(p: &Parser) -> bool {
    p.at(END_KW) && p.nth_at_contextual_kw(1, LOOP_KW)
}

fn at_block_end(p: &Parser) -> bool {
    if !p.at(END_KW) {
        return false;
    }
    !p.nth_at(1, IF_KW) && !p.nth_at(1, CASE_KW) && !p.nth_at_contextual_kw(1, LOOP_KW)
}

fn err_recover_stmt(p: &mut Parser, message: &str, at_end: impl Fn(&Parser) -> bool) {
    let m = p.start();
    p.error(format!("{message}, found {}", p.current()));
    skip_to_stmt_end(p, at_end);
    p.eat(SEMICOLON);
    m.complete(p, ERROR);
}

fn skip_to_stmt_end(p: &mut Parser, at_end: impl Fn(&Parser) -> bool) {
    let mut depth = 0;
    while !p.at(EOF) {
        if depth == 0 && (p.at(SEMICOLON) || at_end(p)) {
            break;
        }
        if p.at(BEGIN_KW) || p.at(CASE_KW) {
            depth += 1;
        } else if p.at(END_KW) && depth > 0 {
            depth -= 1;
        }
        p.bump_any();
    }
}
