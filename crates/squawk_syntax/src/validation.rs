// via: https://github.com/rust-lang/rust-analyzer/blob/d8887c0758bbd2d5f752d5bd405d4491e90e7ed6/crates/syntax/src/validation.rs

//! This module implements syntax validation that the parser doesn't handle.
//!
//! A failed validation emits a diagnostic.

use std::ops::Range;

use either::Either;

use crate::ast::{AstNode, LitKind, PrefixOp};
use crate::quote::{strip_prefixed_quotes, strip_quotes};
use crate::unescape::{
    EscStrError, EscStrValidator, UnicodeEscError, escape_unicode_esc_str, uescape_char,
};
use crate::{
    SyntaxNode, SyntaxToken, ast, match_ast, sql_body::SqlBody, syntax_error::SyntaxError,
};
use squawk_parser::{
    SyntaxKind::*, is_col_name_keyword, is_reserved_keyword, is_type_func_name_keyword,
};
use squawk_rowan::{TextRange, TextSize};
pub(crate) fn validate(root: &SyntaxNode, errors: &mut Vec<SyntaxError>) {
    validate_with(root, errors, |_, _| {});
}

pub(crate) fn validate_with(
    root: &SyntaxNode,
    errors: &mut Vec<SyntaxError>,
    mut validate_node: impl FnMut(&SyntaxNode, &mut Vec<SyntaxError>),
) {
    for token in root.descendant_tokens_of_kind(IDENT) {
        validate_unicode_esc_ident(&token, errors);
    }
    for node in root.descendants() {
        validate_node(&node, errors);
        match_ast! {
            match node {
                ast::Aggregate(it) => validate_aggregate_params(it.param_list(), errors),
                ast::AtomicBody(it) => validate_atomic_body(&it, errors),
                ast::BinExpr(it) => {
                    validate_bin_expr(&it, errors);
                    if let Some(kind) = it.op().and_then(|op| ComparisonKind::from_bin_op(&op))
                        && let Some(lhs) = it.lhs()
                    {
                        validate_compare_op(kind, &lhs, it.syntax().text_range(), errors);
                    }
                },
                ast::BetweenExpr(it) => {
                    if let Some(between) = it.between_token()
                        && let Some(target) = it.target()
                    {
                        validate_compare_op(
                            ComparisonKind::Pattern,
                            &target,
                            between.text_range(),
                            errors,
                        );
                    }
                },
                ast::PostfixExpr(it) => {
                    if let Some(op) = it.op()
                        && let Some(kind) = ComparisonKind::from_postfix_op(&op)
                        && let Some(expr) = it.expr()
                    {
                        validate_compare_op(
                            kind,
                            &expr,
                            op.syntax_element().text_range(),
                            errors,
                        );
                    }
                },
                ast::CallExpr(it) => validate_call_expr(&it, errors),
                ast::CreateAggregate(it) => {
                    validate_aggregate_params(it.param_list(), errors);
                    validate_aggregate_variadic_params(it.param_list(), errors);
                },
                ast::CreateFunction(it) => {
                    validate_create_function(&it, errors);
                    if let Some(name) = it.name() {
                        validate_function_name(&name, errors);
                    }
                    if let Some(body) = it.sql_body() {
                        errors.extend(body.errors());
                    }
                },
                ast::CreateProcedure(it) => {
                    validate_create_procedure(&it, errors);
                    if let Some(body) = it.sql_body() {
                        errors.extend(body.errors());
                    }
                },
                ast::CreateTable(it) => validate_create_table(&it, errors),
                ast::CreateForeignTable(it) => validate_create_foreign_table(&it, errors),
                ast::CreateTableAs(it) => validate_create_table_as(&it, errors),
                ast::CreateView(it) => validate_create_view(&it, errors),
                ast::Truncate(it) => {
                    for action in it.identity_actions().skip(1) {
                        errors.push(SyntaxError::new(
                            "only one of `restart identity` or `continue identity` is allowed",
                            action.syntax().text_range(),
                        ));
                    }
                },
                ast::CreateDomain(it) => {
                    for collate in it
                        .domain_qualifiers()
                        .filter_map(|qualifier| match qualifier {
                            ast::DomainQualifier::Collate(collate) => Some(collate),
                            ast::DomainQualifier::Constraint(_) => None,
                        })
                        .skip(1)
                    {
                        errors.push(SyntaxError::new(
                            "multiple `collate` clauses are not allowed",
                            collate.syntax().text_range(),
                        ));
                    }
                },
                ast::ParamList(it) => validate_ordered_set_variadic(&it, errors),
                ast::ForeignKeyColumnList(it) => {
                    if let Some(period) = it.period_column()
                        && it.column_name_refs().next().is_none()
                    {
                        errors.push(SyntaxError::new(
                            "`period` must follow at least one key column",
                            period.syntax().text_range(),
                        ));
                    }
                },
                ast::CompositeFieldDef(it) => validate_composite_field_def(&it, errors),
                ast::CycleColumnTo(it) => validate_cycle_column_to(&it, errors),
                ast::ArrayBound(it) => validate_array_bound(&it, errors),
                ast::CreateTrigger(it) => {
                    validate_create_trigger(&it, errors);
                    let context = if it.constraint_token().is_some() {
                        ConstraintOptionsContext::ConstraintTrigger
                    } else {
                        ConstraintOptionsContext::Trigger
                    };
                    validate_constraint_options(it.constraint_options(), context, errors);
                },
                ast::AlterConstraint(it) => validate_constraint_options(
                    it.constraint_options(),
                    ConstraintOptionsContext::AlterConstraint,
                    errors,
                ),
                ast::CheckConstraint(it) => validate_constraint_options(
                    it.constraint_options(),
                    constraint_context(it.syntax(), ConstraintKind::Check),
                    errors,
                ),
                ast::DefaultConstraint(it) => {
                    validate_constraint_options(
                        it.constraint_options(),
                        constraint_context(it.syntax(), ConstraintKind::Default),
                        errors,
                    );
                    if let Some(expr) = it.expr() {
                        validate_default_constraint_expr(&expr, errors);
                    }
                },
                ast::ForeignKeyConstraint(it) => validate_constraint_options(
                    it.constraint_options(),
                    constraint_context(it.syntax(), ConstraintKind::ForeignKey),
                    errors,
                ),
                ast::GeneratedConstraint(it) => validate_constraint_options(
                    it.constraint_options(),
                    constraint_context(it.syntax(), ConstraintKind::Generated),
                    errors,
                ),
                ast::NotNullConstraint(it) => validate_constraint_options(
                    it.constraint_options(),
                    constraint_context(it.syntax(), ConstraintKind::NotNull),
                    errors,
                ),
                ast::NullConstraint(it) => validate_constraint_options(
                    it.constraint_options(),
                    constraint_context(it.syntax(), ConstraintKind::Null),
                    errors,
                ),
                ast::PrimaryKeyConstraint(it) => validate_constraint_options(
                    it.constraint_options(),
                    constraint_context(it.syntax(), ConstraintKind::PrimaryKey),
                    errors,
                ),
                ast::ReferencesConstraint(it) => validate_constraint_options(
                    it.constraint_options(),
                    constraint_context(it.syntax(), ConstraintKind::ForeignKey),
                    errors,
                ),
                ast::UniqueConstraint(it) => validate_constraint_options(
                    it.constraint_options(),
                    constraint_context(it.syntax(), ConstraintKind::Unique),
                    errors,
                ),
                ast::ExcludeConstraint(it) => validate_constraint_options(
                    it.constraint_options(),
                    constraint_context(it.syntax(), ConstraintKind::Exclude),
                    errors,
                ),
                ast::CustomOp(it) => validate_custom_op_length(&it, errors),
                ast::Do(it) => validate_do(&it, errors),
                ast::DistinctOn(it) => validate_distinct_on(&it, errors),
                ast::ExceptTableClause(it) => validate_except_table_clause(&it, errors),
                ast::FieldExpr(it) => validate_indirection_base(it.base(), errors),
                ast::IndexExpr(it) => {
                    validate_indirection_base(it.base(), errors);
                    if it.index().is_none() {
                        errors.push(SyntaxError::new(
                            "expected subscript",
                            it.syntax().text_range(),
                        ));
                    }
                },
                ast::FromItem(it) => validate_from_item(&it, errors),
                ast::FuncOptionList(it) => validate_func_option_list(&it, errors),
                ast::RowsFromArg(it) => validate_from_function(it.call_expr(), errors),
                ast::FunctionSig(it) => validate_param_defaults(it.param_list(), errors),
                ast::PathType(it) => {
                    validate_path_type(&it, errors);
                    validate_type_modifiers(&ast::Type::PathType(it), errors);
                },
                ast::TablesampleClause(it) => validate_tablesample_clause(&it, errors),
                ast::PrefixExpr(it) => validate_prefix_expr(&it, errors),
                ast::ProcedureSig(it) => validate_param_defaults(it.param_list(), errors),
                ast::RoutineSig(it) => validate_param_defaults(it.param_list(), errors),
                ast::ArrayExpr(it) => validate_array_expr(&it, errors),
                ast::JoinExpr(it) => validate_join_expr(&it, errors),
                ast::JsonArrayFn(it) => validate_json_array_fn(&it, errors),
                ast::JsonSerializeFn(it) => {
                    if it.expr().is_none() {
                        errors.push(SyntaxError::new(
                            "expected expression",
                            it.syntax().text_range(),
                        ));
                    }
                },
                ast::JsonObjectFn(it) => validate_json_object_fn(&it, errors),
                ast::JsonKeyValue(it) => {
                    if it.value_token().is_some()
                        && let Some(expr) = it.expr()
                    {
                        validate_simple_expr(&expr, errors);
                    }
                },
                ast::XmlPassingDoc(it) => {
                    if let Some(expr) = it.expr() {
                        validate_simple_expr(&expr, errors);
                    }
                },
                ast::Literal(it) => validate_literal(&it, errors),
                ast::NameRef(it) => validate_name_ref(&it, errors),
                ast::NonStandardParam(it) => validate_non_standard_param(&it, errors),
                ast::PartitionItem(it) => {
                    validate_index_elem(it.expr(), errors);
                    if let Some(ast::SortOrder::SortUsing(sort_using)) = it.sort_order() {
                        errors.push(
                            SyntaxError::new(
                                "`using` is only allowed in `order by`",
                                sort_using.syntax().text_range(),
                            )
                            .with_help("use `asc` or `desc`"),
                        );
                    }
                },
                ast::ConflictIndexItem(it) => validate_index_elem(it.expr(), errors),
                ast::PartitionForValuesWith(it) => validate_hash_partition_bounds(&it, errors),
                ast::RelationNameRef(it) => {
                    validate_relation_name_ref(&it, errors);
                    if let Some(path) = it.path_ref() {
                        validate_dotted_name(path.segments().count(), path.syntax(), errors);
                    }
                },
                ast::Path(it) => validate_dotted_name(it.segments().count(), it.syntax(), errors),
                ast::Copy(it) => validate_copy(&it, errors),
                ast::CreateEventTrigger(it) => validate_create_event_trigger(&it, errors),
                ast::StatisticsOnClause(it) => {
                    for expr in it.exprs() {
                        validate_index_elem(Some(expr), errors);
                    }
                },
                ast::ForPublicationObjects(it) => {
                    validate_publication_objects(it.publication_objects(), errors);
                },
                ast::SetPublicationObjects(it) => {
                    validate_publication_objects(it.publication_objects(), errors);
                },
                ast::AddPublicationObjects(it) => {
                    validate_publication_objects(it.publication_objects(), errors);
                },
                ast::DropPublicationObjects(it) => {
                    validate_publication_objects(it.publication_objects(), errors);
                },
                ast::ForAllPublicationObjects(it) => {
                    validate_all_publication_objects(it.all_publication_objects(), errors);
                },
                ast::SetAllPublicationObjectList(it) => {
                    validate_all_publication_objects(it.all_publication_objects(), errors);
                },
                ast::PartitionStrategy(it) => validate_partition_strategy(&it, errors),
                ast::OnUpdateAction(it) => validate_on_update_action(&it, errors),
                ast::GeneratedStored(it) => validate_generated_stored(&it, errors),
                ast::AsPolicyType(it) => validate_as_policy_type(&it, errors),
                ast::JsonEncoding(it) => validate_json_encoding(&it, errors),
                ast::ClusterLegacy(it) => validate_cluster_legacy(&it, errors),
                ast::OptionOwnedBy(it) => validate_option_owned_by(&it, errors),
                ast::CreateGroup(it) => validate_new_role(it.role(), errors),
                ast::CreateRole(it) => validate_new_role(it.role(), errors),
                ast::CreateUser(it) => validate_new_role(it.role(), errors),
                ast::RoleRef(it) => validate_role_ref_group(&it, errors),
                ast::ObjectRole(it) => validate_object_role(&it, errors),
                ast::FrameClause(it) => {
                    if let Some(extent) = it.frame_extent() {
                        validate_frame_extent(&extent, errors);
                    }
                },
                ast::XmlColumnOptionList(it) => validate_xml_column_options(&it, errors),
                ast::Column(it) => validate_column_collations(it.clauses(), errors),
                ast::AddColumn(it) => validate_column_collations(it.clauses(), errors),
                ast::MatchPartial(it) => errors.push(SyntaxError::new(
                    "`match partial` is not supported",
                    it.syntax().text_range(),
                )),
                ast::RoleOptionList(it) => validate_role_option_list(&it, errors),
                ast::RuleStmtList(it) => validate_rule_stmt_list(&it, errors),
                ast::Select(it) => {
                    validate_select(&it, errors);
                    validate_tail_clauses(it.tail_clauses(), errors);
                    validate_with_ties(&ast::SelectVariant::Select(it), errors);
                },
                ast::SelectClause(it) => validate_select_clause(&it, errors),
                ast::SelectInto(it) => {
                    validate_select_into(&it, errors);
                    validate_tail_clauses(it.tail_clauses(), errors);
                    validate_with_ties(&ast::SelectVariant::SelectInto(it), errors);
                },
                ast::CompoundSelect(it) => {
                    validate_tail_clauses(it.tail_clauses(), errors);
                    validate_with_ties(&ast::SelectVariant::CompoundSelect(it), errors);
                },
                ast::ParenSelect(it) => {
                    validate_tail_clauses(it.tail_clauses(), errors);
                    validate_paren_select_options(&it, errors);
                    validate_with_ties(&ast::SelectVariant::ParenSelect(it), errors);
                },
                ast::PlpgsqlExpr(it) => validate_tail_clauses(it.tail_clauses(), errors),
                ast::Table(it) => {
                    validate_tail_clauses(it.tail_clauses(), errors);
                    validate_with_ties(&ast::SelectVariant::Table(it), errors);
                },
                ast::Values(it) => {
                    validate_tail_clauses(it.tail_clauses(), errors);
                    validate_with_ties(&ast::SelectVariant::Values(it), errors);
                },
                ast::SliceExpr(it) => validate_indirection_base(it.base(), errors),
                ast::AlterSetStatistics(it) => validate_alter_set_statistics(&it, errors),
                ast::SetTimeZone(it) => validate_set_time_zone(&it, errors),
                ast::ConfigParameterRef(it) => validate_config_parameter_ref(&it, errors),
                ast::SetColumnList(it) => validate_set_column_list(&it, errors),
                ast::SetSingleColumn(it) => validate_set_single_column(&it, errors),
                ast::ToConfigValue(it) => validate_to_config_value(&it, errors),
                ast::SourceFile(it) => validate_source_file(&it, errors),
                ast::StorageMode(it) => validate_storage_mode(&it, errors),
                ast::TableName(it) => validate_table_name(&it, errors),
                ast::TableNameRef(it) => {
                    validate_reserved_first_token(it.syntax(), errors);
                    if let Some(path) = it.path_ref() {
                        validate_dotted_name(path.segments().count(), path.syntax(), errors);
                    }
                },
                ast::Type(it) => {
                    validate_type_modifiers(&it, errors);
                    validate_length_type_modifiers(&it, errors);
                },
                _ => (),
            }
        }
    }
}

fn validate_distinct_on(distinct_on: &ast::DistinctOn, acc: &mut Vec<SyntaxError>) {
    if distinct_on.exprs().next().is_none() {
        acc.push(SyntaxError::new(
            "expected at least one expression in `distinct on` list",
            distinct_on.syntax().text_range(),
        ));
    }
}

fn validate_except_table_clause(clause: &ast::ExceptTableClause, acc: &mut Vec<SyntaxError>) {
    let mut names = clause.except_table_names();
    let Some(first) = names.next() else {
        return;
    };
    if first.table_token().is_none() {
        acc.push(SyntaxError::new(
            "the first table in an `except` list must use the `table` keyword",
            first.syntax().text_range(),
        ));
    }
    for name in std::iter::once(first).chain(names) {
        if name.table_relation_name().is_none() {
            acc.push(SyntaxError::new(
                "expected table relation name",
                name.syntax().text_range(),
            ));
        }
    }
}

fn validate_from_item(item: &ast::FromItem, acc: &mut Vec<SyntaxError>) {
    let allows_column_defs = match item {
        ast::FromItem::FunctionFromItem(it) => {
            validate_function_only(it.only_token(), acc);
            validate_from_function(it.call_expr(), acc);
            true
        }
        ast::FromItem::ExprFromItem(it) => {
            validate_function_only(it.only_token(), acc);
            true
        }
        ast::FromItem::RowsFromItem(_) => true,
        ast::FromItem::RelationFromItem(it) => {
            validate_relation_from_item(it, acc);
            false
        }
        ast::FromItem::ParenFromItem(it) => {
            validate_paren_from_item(it, acc);
            false
        }
        ast::FromItem::GraphTableFromItem(_)
        | ast::FromItem::JsonTableFromItem(_)
        | ast::FromItem::XmlTableFromItem(_) => false,
    };
    if let Some(alias) = item.alias() {
        validate_from_alias(&alias, allows_column_defs, acc);
    }
}

fn validate_from_alias(
    alias: &ast::FromAlias,
    allows_column_defs: bool,
    acc: &mut Vec<SyntaxError>,
) {
    if !allows_column_defs
        && let Some(ast::FromAliasColumns::ColumnDefList(columns)) = alias.columns()
    {
        acc.push(SyntaxError::new(
            "column definition lists are only allowed for functions",
            columns.syntax().text_range(),
        ));
    }
    if alias.name().is_some() {
        return;
    }
    match alias.columns() {
        Some(ast::FromAliasColumns::ColumnDefList(_)) if alias.as_token().is_some() => (),
        Some(ast::FromAliasColumns::ColumnDefList(_) | ast::FromAliasColumns::ColumnList(_))
        | None => {
            acc.push(SyntaxError::new(
                "expected alias",
                alias.syntax().text_range(),
            ));
        }
    }
}

fn validate_dotted_name(segments: usize, node: &SyntaxNode, acc: &mut Vec<SyntaxError>) {
    if segments > 3 {
        acc.push(
            SyntaxError::new("too many dotted names", node.text_range())
                .with_help("a qualified name has at most three parts, like `database.schema.name`"),
        );
    }
}

fn validate_ordered_set_variadic(params: &ast::ParamList, acc: &mut Vec<SyntaxError>) {
    let Some(order_by) = params.aggregate_order_by() else {
        return;
    };
    let Some(last_direct) = params.params().last() else {
        return;
    };
    if !matches!(last_direct.mode(), Some(ast::ParamMode::ParamVariadic(_))) {
        return;
    }
    let mut ordered = order_by.params();
    let Some(first_ordered) = ordered.next() else {
        return;
    };
    let valid = ordered.next().is_none()
        && matches!(first_ordered.mode(), Some(ast::ParamMode::ParamVariadic(_)));
    if !valid {
        let error = SyntaxError::new(
            "a `variadic` direct argument requires exactly one `variadic` aggregated argument",
            order_by.syntax().text_range(),
        );
        let error = match last_direct.func_type() {
            Some(ty) => error.with_help(format!("use `order by variadic {}`", ty.syntax().text())),
            None => error,
        };
        acc.push(error);
    }
}

fn validate_create_trigger(it: &ast::CreateTrigger, acc: &mut Vec<SyntaxError>) {
    if it.constraint_token().is_none() {
        if let Some(from_table) = it.from_table() {
            acc.push(
                SyntaxError::new(
                    "`from` is only allowed on constraint triggers",
                    from_table.syntax().text_range(),
                )
                .with_help("use `create constraint trigger`"),
            );
        }
        return;
    }
    if let Some(or_replace) = it.or_replace() {
        acc.push(SyntaxError::new(
            "constraint triggers cannot use `or replace`",
            or_replace.syntax().text_range(),
        ));
    }
    match it.timing() {
        Some(ast::Timing::TimingAfter(_)) | None => (),
        Some(timing @ (ast::Timing::TimingBefore(_) | ast::Timing::TimingInsteadOf(_))) => {
            acc.push(
                SyntaxError::new(
                    "constraint triggers must be `after` triggers",
                    timing.syntax().text_range(),
                )
                .with_help("use `after`"),
            );
        }
    }
    if let Some(referencing) = it.referencing() {
        acc.push(SyntaxError::new(
            "constraint triggers cannot use `referencing`",
            referencing.syntax().text_range(),
        ));
    }
    match it.trigger_level() {
        Some(ast::TriggerLevel::ForEachRow(_)) => (),
        Some(ast::TriggerLevel::ForEachStatement(level)) => {
            acc.push(
                SyntaxError::new(
                    "constraint triggers must be `for each row`",
                    level.syntax().text_range(),
                )
                .with_help("use `for each row`"),
            );
        }
        None => {
            let (range, help) = if let Some(when) = it.when_condition() {
                (
                    when.syntax().text_range(),
                    "add `for each row` before `when`",
                )
            } else if let Some(execute) = it.execute_token() {
                (execute.text_range(), "add `for each row` before `execute`")
            } else {
                return;
            };
            acc.push(
                SyntaxError::new("constraint triggers must be `for each row`", range)
                    .with_help(help),
            );
        }
    }
}

fn validate_create_view(it: &ast::CreateView, acc: &mut Vec<SyntaxError>) {
    if it.recursive_token().is_none() {
        return;
    }
    if it.column_list().is_none()
        && let Some(view) = it.view()
    {
        acc.push(
            SyntaxError::new(
                "recursive views require a column list",
                view.syntax().text_range(),
            )
            .with_help("add a column list after the view name"),
        );
    }
    if let Some(check_option) = it.with_check_option() {
        acc.push(SyntaxError::new(
            "recursive views cannot have `with check option`",
            check_option.syntax().text_range(),
        ));
    }
}

fn validate_cycle_column_to(it: &ast::CycleColumnTo, acc: &mut Vec<SyntaxError>) {
    let default = it.default().and_then(|default| default.expr());
    for expr in it.expr().into_iter().chain(default) {
        let is_const = match &expr {
            ast::Expr::Literal(_) => true,
            ast::Expr::CastExpr(cast) => {
                cast.colon_colon().is_none()
                    && cast.cast_token().is_none()
                    && cast.treat_token().is_none()
            }
            ast::Expr::ArrayExpr(_)
            | ast::Expr::BetweenExpr(_)
            | ast::Expr::BinExpr(_)
            | ast::Expr::CallExpr(_)
            | ast::Expr::CaseExpr(_)
            | ast::Expr::Collate(_)
            | ast::Expr::FieldExpr(_)
            | ast::Expr::IndexExpr(_)
            | ast::Expr::NameRef(_)
            | ast::Expr::ParenExpr(_)
            | ast::Expr::PostfixExpr(_)
            | ast::Expr::PrefixExpr(_)
            | ast::Expr::SliceExpr(_)
            | ast::Expr::TupleExpr(_) => false,
        };
        if !is_const {
            acc.push(SyntaxError::new(
                "cycle mark values must be constants",
                expr.syntax().text_range(),
            ));
        }
    }
}

fn validate_simple_expr(expr: &ast::Expr, acc: &mut Vec<SyntaxError>) {
    let valid = match expr {
        ast::Expr::CastExpr(cast) => cast.colon_colon().is_none(),
        ast::Expr::ArrayExpr(_)
        | ast::Expr::CallExpr(_)
        | ast::Expr::CaseExpr(_)
        | ast::Expr::FieldExpr(_)
        | ast::Expr::IndexExpr(_)
        | ast::Expr::Literal(_)
        | ast::Expr::NameRef(_)
        | ast::Expr::ParenExpr(_)
        | ast::Expr::SliceExpr(_)
        | ast::Expr::TupleExpr(_) => true,
        ast::Expr::BetweenExpr(_)
        | ast::Expr::BinExpr(_)
        | ast::Expr::Collate(_)
        | ast::Expr::PostfixExpr(_)
        | ast::Expr::PrefixExpr(_) => false,
    };
    if !valid {
        acc.push(
            SyntaxError::new(
                "expected parenthesized expression",
                expr.syntax().text_range(),
            )
            .with_help("wrap the expression in parentheses"),
        );
    }
}

fn validate_indirection_base(base: Option<ast::Expr>, acc: &mut Vec<SyntaxError>) {
    let Some(base) = base else {
        return;
    };
    if let ast::Expr::FieldExpr(field) = &base
        && let Some(star) = field.star_token()
    {
        acc.push(SyntaxError::new(
            "`*` cannot be followed by a field or subscript",
            star.text_range(),
        ));
        return;
    }
    let valid = match &base {
        ast::Expr::NameRef(name_ref) => name_ref
            .syntax()
            .first_token()
            .is_none_or(|token| !is_reserved_keyword(token.kind())),
        ast::Expr::Literal(lit) => matches!(lit.kind(), Some(LitKind::PositionalParam(_))),
        ast::Expr::FieldExpr(_)
        | ast::Expr::IndexExpr(_)
        | ast::Expr::SliceExpr(_)
        | ast::Expr::ParenExpr(_) => true,
        ast::Expr::ArrayExpr(_)
        | ast::Expr::BetweenExpr(_)
        | ast::Expr::BinExpr(_)
        | ast::Expr::CallExpr(_)
        | ast::Expr::CaseExpr(_)
        | ast::Expr::CastExpr(_)
        | ast::Expr::Collate(_)
        | ast::Expr::PostfixExpr(_)
        | ast::Expr::PrefixExpr(_)
        | ast::Expr::TupleExpr(_) => false,
    };
    if !valid {
        acc.push(
            SyntaxError::new(
                "a field or subscript cannot follow this expression",
                base.syntax().text_range(),
            )
            .with_help("wrap the expression in parentheses"),
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ConstraintKind {
    Check,
    Default,
    Exclude,
    ForeignKey,
    Generated,
    NotNull,
    Null,
    PrimaryKey,
    Unique,
}

impl ConstraintKind {
    fn name(self) -> &'static str {
        match self {
            ConstraintKind::Check => "check",
            ConstraintKind::Default => "default",
            ConstraintKind::Exclude => "exclude",
            ConstraintKind::ForeignKey => "foreign key",
            ConstraintKind::Generated => "generated",
            ConstraintKind::NotNull => "not null",
            ConstraintKind::Null => "null",
            ConstraintKind::PrimaryKey => "primary key",
            ConstraintKind::Unique => "unique",
        }
    }

    fn supports_deferrable(self) -> bool {
        match self {
            ConstraintKind::Exclude
            | ConstraintKind::ForeignKey
            | ConstraintKind::PrimaryKey
            | ConstraintKind::Unique => true,
            ConstraintKind::Check
            | ConstraintKind::Default
            | ConstraintKind::Generated
            | ConstraintKind::NotNull
            | ConstraintKind::Null => false,
        }
    }

    fn supports_enforced(self) -> bool {
        match self {
            ConstraintKind::Check | ConstraintKind::ForeignKey => true,
            ConstraintKind::Default
            | ConstraintKind::Exclude
            | ConstraintKind::Generated
            | ConstraintKind::NotNull
            | ConstraintKind::Null
            | ConstraintKind::PrimaryKey
            | ConstraintKind::Unique => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ConstraintPosition {
    Column,
    Table,
    CreateDomain,
    AlterDomain,
}

impl ConstraintPosition {
    fn of(constraint: &SyntaxNode) -> ConstraintPosition {
        let Some(parent) = constraint.parent() else {
            return ConstraintPosition::Table;
        };
        match parent.kind() {
            COLUMN | ADD_COLUMN => ConstraintPosition::Column,
            CREATE_DOMAIN => ConstraintPosition::CreateDomain,
            ADD_CONSTRAINT
                if parent
                    .parent()
                    .is_some_and(|grandparent| grandparent.kind() == ALTER_DOMAIN) =>
            {
                ConstraintPosition::AlterDomain
            }
            _ => ConstraintPosition::Table,
        }
    }

    fn is_domain(self) -> bool {
        matches!(
            self,
            ConstraintPosition::CreateDomain | ConstraintPosition::AlterDomain
        )
    }

    fn uses_column_rules(self) -> bool {
        matches!(
            self,
            ConstraintPosition::Column | ConstraintPosition::CreateDomain
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ConstraintOptionsContext {
    AlterConstraint,
    Constraint {
        kind: ConstraintKind,
        position: ConstraintPosition,
    },
    ConstraintTrigger,
    Trigger,
}

fn constraint_context(constraint: &SyntaxNode, kind: ConstraintKind) -> ConstraintOptionsContext {
    ConstraintOptionsContext::Constraint {
        kind,
        position: ConstraintPosition::of(constraint),
    }
}

fn constraint_option_keyword(option: &ast::ConstraintOption) -> &'static str {
    match option {
        ast::ConstraintOption::DeferrableConstraintOption(_) => "deferrable",
        ast::ConstraintOption::NotDeferrableConstraintOption(_) => "not deferrable",
        ast::ConstraintOption::InitiallyDeferredConstraintOption(_) => "initially deferred",
        ast::ConstraintOption::InitiallyImmediateConstraintOption(_) => "initially immediate",
        ast::ConstraintOption::Enforced(_) => "enforced",
        ast::ConstraintOption::NotEnforced(_) => "not enforced",
        ast::ConstraintOption::NotValid(_) => "not valid",
        ast::ConstraintOption::NoInherit(_) => "no inherit",
        ast::ConstraintOption::Inherit(_) => "inherit",
    }
}

fn unsupported_option(option: &ast::ConstraintOption, kind: ConstraintKind) -> SyntaxError {
    SyntaxError::new(
        format!(
            "`{}` is not allowed on `{}` constraints",
            constraint_option_keyword(option),
            kind.name()
        ),
        option.syntax().text_range(),
    )
}

fn validate_constraint_options(
    options: ast::AstChildren<ast::ConstraintOption>,
    context: ConstraintOptionsContext,
    acc: &mut Vec<SyntaxError>,
) {
    let mut deferrable: Option<bool> = None;
    let mut initially_deferred: Option<bool> = None;
    let mut enforced: Option<bool> = None;
    let mut initially_deferred_range = None;
    let mut inherit_range = None;
    let mut has_other_option = false;
    for option in options {
        let range = option.syntax().text_range();
        if context == ConstraintOptionsContext::Trigger {
            acc.push(
                SyntaxError::new("constraint options require a constraint trigger", range)
                    .with_help("use `create constraint trigger`"),
            );
            return;
        }
        if matches!(option, ast::ConstraintOption::Inherit(_)) {
            inherit_range = Some(range);
        } else {
            has_other_option = true;
        }
        let error = match &option {
            ast::ConstraintOption::DeferrableConstraintOption(_)
            | ast::ConstraintOption::NotDeferrableConstraintOption(_)
            | ast::ConstraintOption::InitiallyDeferredConstraintOption(_)
            | ast::ConstraintOption::InitiallyImmediateConstraintOption(_) => {
                let is_deferral = matches!(
                    option,
                    ast::ConstraintOption::DeferrableConstraintOption(_)
                        | ast::ConstraintOption::NotDeferrableConstraintOption(_)
                );
                let enables = matches!(
                    option,
                    ast::ConstraintOption::DeferrableConstraintOption(_)
                        | ast::ConstraintOption::InitiallyDeferredConstraintOption(_)
                );
                if matches!(
                    option,
                    ast::ConstraintOption::InitiallyDeferredConstraintOption(_)
                ) {
                    initially_deferred_range = Some(range);
                }
                let previous = if is_deferral {
                    deferrable.replace(enables)
                } else {
                    initially_deferred.replace(enables)
                };
                match context {
                    ConstraintOptionsContext::Constraint { kind, position }
                        if !kind.supports_deferrable()
                            && (enables || position.uses_column_rules()) =>
                    {
                        Some(unsupported_option(&option, kind))
                    }
                    ConstraintOptionsContext::AlterConstraint
                    | ConstraintOptionsContext::Constraint { .. }
                    | ConstraintOptionsContext::ConstraintTrigger
                    | ConstraintOptionsContext::Trigger => previous
                        .is_some()
                        .then(|| SyntaxError::new(CONFLICTING_OPTIONS, range)),
                }
            }
            ast::ConstraintOption::Enforced(_) | ast::ConstraintOption::NotEnforced(_) => {
                let is_enforced = matches!(option, ast::ConstraintOption::Enforced(_));
                match context {
                    ConstraintOptionsContext::Constraint { position, .. }
                        if position.is_domain() =>
                    {
                        Some(SyntaxError::new(
                            "domain constraints cannot be `enforced` or `not enforced`",
                            range,
                        ))
                    }
                    ConstraintOptionsContext::ConstraintTrigger if !is_enforced => Some(
                        SyntaxError::new("constraint triggers cannot be `not enforced`", range),
                    ),
                    ConstraintOptionsContext::Constraint { kind, .. }
                        if !kind.supports_enforced() =>
                    {
                        Some(unsupported_option(&option, kind))
                    }
                    ConstraintOptionsContext::AlterConstraint
                    | ConstraintOptionsContext::Constraint { .. }
                    | ConstraintOptionsContext::ConstraintTrigger
                    | ConstraintOptionsContext::Trigger => enforced
                        .replace(is_enforced)
                        .is_some()
                        .then(|| SyntaxError::new(CONFLICTING_OPTIONS, range)),
                }
            }
            ast::ConstraintOption::NotValid(_) => match context {
                ConstraintOptionsContext::AlterConstraint => Some(SyntaxError::new(
                    "constraints cannot be altered to be `not valid`",
                    range,
                )),
                ConstraintOptionsContext::ConstraintTrigger => Some(SyntaxError::new(
                    "constraint triggers cannot be `not valid`",
                    range,
                )),
                ConstraintOptionsContext::Constraint {
                    position: ConstraintPosition::Column,
                    ..
                } => Some(
                    SyntaxError::new("`not valid` is not allowed on column constraints", range)
                        .with_help("use a table constraint instead"),
                ),
                ConstraintOptionsContext::Constraint {
                    position: ConstraintPosition::CreateDomain,
                    ..
                } => Some(
                    SyntaxError::new("`not valid` is not allowed in `create domain`", range)
                        .with_help("add the constraint with `alter domain` instead"),
                ),
                ConstraintOptionsContext::Constraint {
                    kind,
                    position: ConstraintPosition::Table,
                } if !matches!(
                    kind,
                    ConstraintKind::Check | ConstraintKind::NotNull | ConstraintKind::ForeignKey
                ) =>
                {
                    Some(unsupported_option(&option, kind))
                }
                ConstraintOptionsContext::Constraint {
                    kind,
                    position: ConstraintPosition::AlterDomain,
                } if kind != ConstraintKind::Check => Some(unsupported_option(&option, kind)),
                ConstraintOptionsContext::Constraint { .. } | ConstraintOptionsContext::Trigger => {
                    None
                }
            },
            ast::ConstraintOption::NoInherit(_) => match context {
                ConstraintOptionsContext::ConstraintTrigger => Some(SyntaxError::new(
                    "`no inherit` is only allowed on `check` and `not null` constraints",
                    range,
                )),
                ConstraintOptionsContext::Constraint { kind, .. }
                    if !matches!(kind, ConstraintKind::Check | ConstraintKind::NotNull) =>
                {
                    Some(SyntaxError::new(
                        "`no inherit` is only allowed on `check` and `not null` constraints",
                        range,
                    ))
                }
                ConstraintOptionsContext::AlterConstraint
                | ConstraintOptionsContext::Constraint { .. }
                | ConstraintOptionsContext::Trigger => None,
            },
            ast::ConstraintOption::Inherit(_) => match context {
                ConstraintOptionsContext::AlterConstraint => None,
                ConstraintOptionsContext::Constraint { .. }
                | ConstraintOptionsContext::ConstraintTrigger
                | ConstraintOptionsContext::Trigger => Some(SyntaxError::new(
                    "`inherit` is only allowed with `alter constraint`",
                    range,
                )),
            },
        };
        if let Some(error) = error {
            acc.push(error);
        }
    }
    if context == ConstraintOptionsContext::AlterConstraint
        && has_other_option
        && let Some(range) = inherit_range
    {
        acc.push(SyntaxError::new(
            "`inherit` cannot be combined with other constraint options",
            range,
        ));
    }
    if deferrable == Some(false)
        && let Some(range) = initially_deferred_range
    {
        acc.push(SyntaxError::new(
            "`initially deferred` requires `deferrable`",
            range,
        ));
    }
}

fn validate_index_elem(expr: Option<ast::Expr>, acc: &mut Vec<SyntaxError>) {
    let Some(expr) = expr else {
        return;
    };
    if !is_bare_index_expr(&expr) {
        acc.push(
            SyntaxError::new(
                "expected column name or function call",
                expr.syntax().text_range(),
            )
            .with_help("wrap the expression in parentheses"),
        );
    }
}

fn is_bare_index_expr(expr: &ast::Expr) -> bool {
    match expr {
        ast::Expr::NameRef(name_ref) => name_ref.syntax().first_token().is_none_or(|token| {
            !is_reserved_keyword(token.kind()) && !is_type_func_name_keyword(token.kind())
        }),
        ast::Expr::CastExpr(cast) => cast.cast_token().is_some() || cast.treat_token().is_some(),
        ast::Expr::Collate(collate) => collate.expr().is_some_and(|it| is_bare_index_expr(&it)),
        ast::Expr::CallExpr(_) | ast::Expr::ParenExpr(_) => true,
        ast::Expr::ArrayExpr(_)
        | ast::Expr::BetweenExpr(_)
        | ast::Expr::BinExpr(_)
        | ast::Expr::CaseExpr(_)
        | ast::Expr::FieldExpr(_)
        | ast::Expr::IndexExpr(_)
        | ast::Expr::Literal(_)
        | ast::Expr::PostfixExpr(_)
        | ast::Expr::PrefixExpr(_)
        | ast::Expr::SliceExpr(_)
        | ast::Expr::TupleExpr(_) => false,
    }
}

fn validate_from_function(call: Option<ast::CallExpr>, acc: &mut Vec<SyntaxError>) {
    if let Some(call) = call
        && call.function_like_keyword() == Some(ast::FunctionLikeKeyword::Grouping)
    {
        acc.push(SyntaxError::new(
            "`grouping` cannot be used in a `from` clause",
            call.syntax().text_range(),
        ));
    }
}

fn validate_function_only(only: Option<SyntaxToken>, acc: &mut Vec<SyntaxError>) {
    if let Some(only) = only {
        acc.push(SyntaxError::new(
            "`only` cannot be used with a function call",
            only.text_range(),
        ));
    }
}

fn validate_hash_partition_bounds(it: &ast::PartitionForValuesWith, acc: &mut Vec<SyntaxError>) {
    let mut seen_modulus = false;
    let mut seen_remainder = false;
    for bound in it.bounds() {
        let Some(token) = bound.syntax().first_token() else {
            continue;
        };
        let actual = ast::normalize_name_node(bound.syntax());
        match actual.as_ref() {
            "modulus" if !seen_modulus => seen_modulus = true,
            "remainder" if !seen_remainder => seen_remainder = true,
            "modulus" | "remainder" => {
                acc.push(SyntaxError::new(
                    format!("`{actual}` specified more than once"),
                    bound.syntax().text_range(),
                ));
            }
            _ => {
                let message = if !seen_modulus {
                    format!("expected `modulus`, found `{actual}`")
                } else if !seen_remainder {
                    format!("expected `remainder`, found `{actual}`")
                } else {
                    format!("unknown hash partition bound `{actual}`")
                };
                acc.push(SyntaxError::new(message, token.text_range()));
                return;
            }
        }
    }
    if !seen_modulus || !seen_remainder {
        acc.push(SyntaxError::new(
            "expected `modulus` and `remainder`",
            it.syntax().text_range(),
        ));
    }
}

fn validate_name_ref(name_ref: &ast::NameRef, acc: &mut Vec<SyntaxError>) {
    let Some(token) = name_ref.syntax().first_token() else {
        return;
    };
    if token.kind() == CURRENT_SCHEMA_KW || !is_type_func_name_keyword(token.kind()) {
        return;
    }
    let Some(parent) = name_ref.syntax().parent() else {
        return;
    };
    match parent.kind() {
        CALL_EXPR => return,
        // okay when it's namespaced `t.left`
        FIELD_EXPR if parent.first_child().as_ref() != Some(name_ref.syntax()) => return,
        ARG if is_trigger_arg(&parent) => return,
        _ => (),
    }
    acc.push(SyntaxError::new(
        format!("`{}` is a reserved keyword", token.text()),
        token.text_range(),
    ));
}

fn is_trigger_arg(arg: &SyntaxNode) -> bool {
    arg.parent()
        .and_then(ast::ArgList::cast)
        .and_then(|list| list.syntax().parent())
        .and_then(ast::CallExpr::cast)
        .and_then(|call| call.syntax().parent())
        .is_some_and(|node| ast::CreateTrigger::can_cast(node.kind()))
}

// err: `create table left ()`
// ok:  `create table foo.left ()`
fn validate_table_name(table_name: &ast::TableName, acc: &mut Vec<SyntaxError>) {
    let Some(token) = table_name.syntax().first_token() else {
        return;
    };
    if !is_type_func_name_keyword(token.kind()) {
        return;
    }
    acc.push(SyntaxError::new(
        format!("`{}` is a reserved keyword", token.text()),
        token.text_range(),
    ));
}

fn validate_reserved_first_token(node: &SyntaxNode, acc: &mut Vec<SyntaxError>) {
    let Some(token) = node.first_token() else {
        return;
    };
    if is_reserved_keyword(token.kind()) || is_type_func_name_keyword(token.kind()) {
        acc.push(SyntaxError::new(
            format!("`{}` is a reserved keyword", token.text()),
            token.text_range(),
        ));
    }
}

fn validate_relation_name_ref(name_ref: &ast::RelationNameRef, acc: &mut Vec<SyntaxError>) {
    if let Some(segment) = name_ref.path_ref().and_then(|it| it.segment())
        && segment.syntax().text_range().is_empty()
    {
        acc.push(SyntaxError::new(
            "expected name after `.`",
            segment.syntax().text_range(),
        ));
        return;
    }
    validate_reserved_first_token(name_ref.syntax(), acc);
}

fn validate_column_collations(
    clauses: ast::AstChildren<ast::ColumnClause>,
    acc: &mut Vec<SyntaxError>,
) {
    for collate in clauses
        .filter_map(|clause| match clause {
            ast::ColumnClause::Collate(collate) => Some(collate),
            ast::ColumnClause::AlterOptionList(_)
            | ast::ColumnClause::ColumnConstraint(_)
            | ast::ColumnClause::CompressionMethod(_)
            | ast::ColumnClause::Storage(_)
            | ast::ColumnClause::WithOptions(_) => None,
        })
        .skip(1)
    {
        acc.push(SyntaxError::new(
            "multiple `collate` clauses are not allowed",
            collate.syntax().text_range(),
        ));
    }
}

fn validate_xml_column_options(list: &ast::XmlColumnOptionList, acc: &mut Vec<SyntaxError>) {
    let mut default = false;
    let mut path = false;
    for option in list.xml_column_options() {
        let (seen, message) = match &option {
            ast::XmlColumnOption::OptionDefault(_) => {
                (&mut default, "only one `default` value is allowed")
            }
            ast::XmlColumnOption::OptionPath(_) => (&mut path, "only one `path` value is allowed"),
            ast::XmlColumnOption::OptionIdent(_)
            | ast::XmlColumnOption::OptionNotNull(_)
            | ast::XmlColumnOption::OptionNull(_) => continue,
        };
        if *seen {
            acc.push(SyntaxError::new(message, option.syntax().text_range()));
        }
        *seen = true;
    }
}

fn validate_frame_extent(extent: &ast::FrameExtent, acc: &mut Vec<SyntaxError>) {
    let (start, end) = match extent {
        ast::FrameExtent::FrameBound(bound) => (Some(bound.clone()), None),
        ast::FrameExtent::FrameBetween(between) => (between.start(), between.end()),
    };
    if let Some(ast::FrameBound::UnboundedFollowing(start)) = &start {
        acc.push(SyntaxError::new(
            "frame start cannot be `unbounded following`",
            start.syntax().text_range(),
        ));
        return;
    }
    if let Some(ast::FrameBound::UnboundedPreceding(end)) = &end {
        acc.push(SyntaxError::new(
            "frame end cannot be `unbounded preceding`",
            end.syntax().text_range(),
        ));
        return;
    }
    let message = if let (Some(ast::FrameBound::ExprFollowing(_)), None) = (&start, &end) {
        "frame starting from a following row cannot end with the current row"
    } else if let (Some(ast::FrameBound::CurrentRow(_)), Some(ast::FrameBound::ExprPreceding(_))) =
        (&start, &end)
    {
        "frame starting from the current row cannot have preceding rows"
    } else if let (
        Some(ast::FrameBound::ExprFollowing(_)),
        Some(ast::FrameBound::ExprPreceding(_) | ast::FrameBound::CurrentRow(_)),
    ) = (&start, &end)
    {
        "frame starting from a following row cannot have preceding rows"
    } else {
        return;
    };
    acc.push(SyntaxError::new(message, extent.syntax().text_range()));
}

fn validate_object_role(it: &ast::ObjectRole, acc: &mut Vec<SyntaxError>) {
    let Some(value) = it.role_ref().and_then(|role_ref| role_ref.role_ref_value()) else {
        return;
    };
    match value {
        ast::RoleRefValue::RoleNameRef(_) => (),
        ast::RoleRefValue::RoleRefCurrentRole(_)
        | ast::RoleRefValue::RoleRefCurrentUser(_)
        | ast::RoleRefValue::RoleRefSessionUser(_) => {
            acc.push(
                SyntaxError::new("expected role name", value.syntax().text_range())
                    .with_help("special role specifiers are not allowed here"),
            );
        }
    }
}

fn validate_role_ref_group(role_ref: &ast::RoleRef, acc: &mut Vec<SyntaxError>) {
    let Some(group) = role_ref.group_token() else {
        return;
    };
    let stmt = role_ref
        .syntax()
        .parent()
        .filter(|it| it.kind() == ROLE_REF_LIST)
        .and_then(|it| it.parent());
    let allowed = stmt.is_some_and(|stmt| {
        if let Some(grant) = ast::Grant::cast(stmt.clone()) {
            grant.on_privilege_objects_clause().is_some()
        } else if let Some(revoke) = ast::Revoke::cast(stmt.clone()) {
            revoke.on_privilege_objects_clause().is_some()
        } else {
            matches!(
                stmt.kind(),
                GRANT_DEFAULT_PRIVILEGES | REVOKE_DEFAULT_PRIVILEGES
            )
        }
    });
    if !allowed {
        acc.push(SyntaxError::new(
            "`group` is only allowed when granting or revoking privileges",
            group.text_range(),
        ));
    }
}

fn validate_publication_objects(
    objects: ast::AstChildren<ast::PublicationObject>,
    acc: &mut Vec<SyntaxError>,
) {
    let mut objects = objects.peekable();
    if let Some(first) = objects.peek() {
        let has_kind = match first {
            ast::PublicationObject::PublicationObjectTable(table) => table.table_token().is_some(),
            ast::PublicationObject::PublicationObjectTablesInSchema(_) => true,
            ast::PublicationObject::PublicationObjectCurrentSchema(_) => false,
        };
        if !has_kind {
            acc.push(
                SyntaxError::new(
                    "expected `table` or `tables in schema`",
                    first.syntax().text_range(),
                )
                .with_help("start the list with `table` or `tables in schema`"),
            );
        }
    }
    let mut in_schema = false;
    for object in objects {
        validate_publication_object(&object, acc);
        in_schema = match &object {
            ast::PublicationObject::PublicationObjectTable(table) => {
                if in_schema && table.table_token().is_none() {
                    validate_publication_schema_continuation(table, acc);
                    true
                } else {
                    false
                }
            }
            ast::PublicationObject::PublicationObjectTablesInSchema(_)
            | ast::PublicationObject::PublicationObjectCurrentSchema(_) => true,
        };
    }
}

fn validate_publication_schema_continuation(
    table: &ast::PublicationObjectTable,
    acc: &mut Vec<SyntaxError>,
) {
    if let Some(path) = table.table_name_ref().and_then(|name| name.path_ref())
        && path.qualifier().is_some()
    {
        acc.push(SyntaxError::new(
            "schema name cannot be qualified",
            path.syntax().text_range(),
        ));
    }
    if let Some(where_clause) = table.where_condition_clause() {
        acc.push(SyntaxError::new(
            "`where` is not allowed with `tables in schema`",
            where_clause.syntax().text_range(),
        ));
    }
    if let Some(columns) = table.column_ref_list() {
        acc.push(SyntaxError::new(
            "column lists are not allowed with `tables in schema`",
            columns.syntax().text_range(),
        ));
    }
    if let Some(only) = table.only_token() {
        acc.push(SyntaxError::new(
            "`only` is not allowed with `tables in schema`",
            only.text_range(),
        ));
    }
    if let Some(star) = table.star_token() {
        acc.push(SyntaxError::new(
            "`*` is not allowed with `tables in schema`",
            star.text_range(),
        ));
    }
}

fn validate_publication_object(object: &ast::PublicationObject, acc: &mut Vec<SyntaxError>) {
    match object {
        ast::PublicationObject::PublicationObjectTable(table) => {
            if table.only_token().is_none()
                && let Some(l_paren) = table.l_paren_token()
            {
                acc.push(
                    SyntaxError::new(
                        "parentheses around the table name require `only`",
                        l_paren.text_range(),
                    )
                    .with_help("remove the parentheses or add `only`"),
                );
            }
            if table.only_token().is_some()
                && let Some(star) = table.star_token()
            {
                acc.push(SyntaxError::new(
                    "`*` cannot be used with `only`",
                    star.text_range(),
                ));
            }
        }
        ast::PublicationObject::PublicationObjectCurrentSchema(_) => (),
        ast::PublicationObject::PublicationObjectTablesInSchema(schema) => {
            if let Some(where_clause) = schema.where_condition_clause() {
                acc.push(SyntaxError::new(
                    "`where` is not allowed with `tables in schema`",
                    where_clause.syntax().text_range(),
                ));
            }
        }
    }
}

fn validate_all_publication_objects(
    objects: ast::AstChildren<ast::AllPublicationObject>,
    acc: &mut Vec<SyntaxError>,
) {
    let mut seen_tables = false;
    let mut seen_sequences = false;
    for object in objects {
        let seen = match object {
            ast::AllPublicationObject::AllPublicationTables(_) => &mut seen_tables,
            ast::AllPublicationObject::AllPublicationSequences(_) => &mut seen_sequences,
        };
        if *seen {
            acc.push(SyntaxError::new(
                CONFLICTING_OPTIONS,
                object.syntax().text_range(),
            ));
        }
        *seen = true;
    }
}

fn validate_create_event_trigger(it: &ast::CreateEventTrigger, acc: &mut Vec<SyntaxError>) {
    let Some(call) = it.call_expr() else {
        return;
    };
    if call.expr().is_none() {
        acc.push(SyntaxError::new(
            "expected function name",
            call.syntax().text_range(),
        ));
        return;
    }
    if let Some(token) = call
        .expr()
        .and_then(|expr| expr.as_name_ref())
        .and_then(|name_ref| name_ref.syntax().first_token())
        && (is_col_name_keyword(token.kind()) || is_reserved_keyword(token.kind()))
    {
        acc.push(SyntaxError::new(
            format!("invalid function name `{}`", token.text()),
            token.text_range(),
        ));
    }
    if let Some(arg_list) = call.arg_list()
        && arg_list.args().next().is_some()
    {
        acc.push(SyntaxError::new(
            "event trigger functions cannot take arguments",
            arg_list.syntax().text_range(),
        ));
    }
}

fn validate_default_constraint_expr(expr: &ast::Expr, acc: &mut Vec<SyntaxError>) {
    let needs_parens = match expr {
        ast::Expr::BinExpr(bin_expr) => match bin_expr.op() {
            Some(
                ast::BinOp::And(_)
                | ast::BinOp::AtTimeZone(_)
                | ast::BinOp::Escape(_)
                | ast::BinOp::Ilike(_)
                | ast::BinOp::In(_)
                | ast::BinOp::Is(_)
                | ast::BinOp::IsNot(_)
                | ast::BinOp::Like(_)
                | ast::BinOp::NotIlike(_)
                | ast::BinOp::NotIn(_)
                | ast::BinOp::NotLike(_)
                | ast::BinOp::NotSimilarTo(_)
                | ast::BinOp::Or(_)
                | ast::BinOp::Overlaps(_)
                | ast::BinOp::SimilarTo(_),
            ) => true,
            Some(
                ast::BinOp::Caret(_)
                | ast::BinOp::ColonColon(_)
                | ast::BinOp::ColonEq(_)
                | ast::BinOp::CustomOp(_)
                | ast::BinOp::Eq(_)
                | ast::BinOp::FatArrow(_)
                | ast::BinOp::Gteq(_)
                | ast::BinOp::IsDistinctFrom(_)
                | ast::BinOp::IsNotDistinctFrom(_)
                | ast::BinOp::LAngle(_)
                | ast::BinOp::Lteq(_)
                | ast::BinOp::Minus(_)
                | ast::BinOp::Neq(_)
                | ast::BinOp::Neqb(_)
                | ast::BinOp::OperatorCall(_)
                | ast::BinOp::Percent(_)
                | ast::BinOp::Plus(_)
                | ast::BinOp::RAngle(_)
                | ast::BinOp::Slash(_)
                | ast::BinOp::Star(_),
            )
            | None => false,
        },
        ast::Expr::PrefixExpr(prefix_expr) => {
            matches!(prefix_expr.op(), Some(ast::PrefixOp::Not(_)))
        }
        ast::Expr::PostfixExpr(postfix_expr) => !matches!(
            postfix_expr.op(),
            Some(ast::PostfixOp::IsDocument(_) | ast::PostfixOp::IsNotDocument(_)) | None
        ),
        ast::Expr::BetweenExpr(_) => true,
        ast::Expr::ArrayExpr(_)
        | ast::Expr::Collate(_)
        | ast::Expr::CallExpr(_)
        | ast::Expr::CaseExpr(_)
        | ast::Expr::CastExpr(_)
        | ast::Expr::FieldExpr(_)
        | ast::Expr::IndexExpr(_)
        | ast::Expr::Literal(_)
        | ast::Expr::NameRef(_)
        | ast::Expr::ParenExpr(_)
        | ast::Expr::SliceExpr(_)
        | ast::Expr::TupleExpr(_) => false,
    };
    if needs_parens {
        acc.push(
            SyntaxError::new(
                "this default expression needs parentheses",
                expr.syntax().text_range(),
            )
            .with_help("wrap the expression in parentheses"),
        );
    }
}

fn validate_copy(it: &ast::Copy, acc: &mut Vec<SyntaxError>) {
    if let Some(ast::CopyDirection::CopyTo(_)) = it.copy_direction()
        && let Some(where_clause) = it.where_clause()
    {
        acc.push(SyntaxError::new(
            "`where` is not allowed with `copy to`",
            where_clause.syntax().text_range(),
        ));
    }
}

fn validate_partition_strategy(it: &ast::PartitionStrategy, acc: &mut Vec<SyntaxError>) {
    let Some(ident) = it.ident_token() else {
        return;
    };
    let name = ast::normalize_name_node(it.syntax());
    if !matches!(name.as_ref(), "list" | "hash") {
        acc.push(SyntaxError::new(
            format!("unknown partitioning strategy `{name}`"),
            ident.text_range(),
        ));
    }
}

fn validate_on_update_action(it: &ast::OnUpdateAction, acc: &mut Vec<SyntaxError>) {
    let column_list = match it.ref_action() {
        Some(ast::RefAction::SetNullColumns(it)) => it.column_ref_list(),
        Some(ast::RefAction::SetDefaultColumns(it)) => it.column_ref_list(),
        Some(
            ast::RefAction::Cascade(_) | ast::RefAction::NoAction(_) | ast::RefAction::Restrict(_),
        )
        | None => None,
    };
    if let Some(column_list) = column_list {
        acc.push(SyntaxError::new(
            "a column list is only allowed with `on delete`",
            column_list.syntax().text_range(),
        ));
    }
}

fn validate_generated_stored(it: &ast::GeneratedStored, acc: &mut Vec<SyntaxError>) {
    if let Some(ast::GeneratedWhen::GeneratedByDefault(by_default)) = it.generated_when() {
        acc.push(
            SyntaxError::new(
                "generated columns must be `generated always`",
                by_default.syntax().text_range(),
            )
            .with_help("use `generated always as (...)`"),
        );
    }
}

fn validate_as_policy_type(it: &ast::AsPolicyType, acc: &mut Vec<SyntaxError>) {
    let Some(ident) = it.ident_token() else {
        return;
    };
    let text = ident.text();
    let unquoted = text.strip_prefix('"').and_then(|it| it.strip_suffix('"'));
    let valid = ["permissive", "restrictive"]
        .iter()
        .any(|it| unquoted.map_or_else(|| text.eq_ignore_ascii_case(it), |name| name == *it));
    if !valid {
        acc.push(SyntaxError::new(
            format!("unknown row security option `{text}`"),
            ident.text_range(),
        ));
    }
}

fn validate_json_encoding(it: &ast::JsonEncoding, acc: &mut Vec<SyntaxError>) {
    let Some(ident) = it.ident_token() else {
        return;
    };
    let name = ast::normalize_name_node(it.syntax());
    if !matches!(name.as_ref(), "utf8" | "utf16" | "utf32") {
        acc.push(SyntaxError::new(
            format!("unknown JSON encoding `{name}`"),
            ident.text_range(),
        ));
    }
}

fn validate_option_owned_by(it: &ast::OptionOwnedBy, acc: &mut Vec<SyntaxError>) {
    if let Some(ast::OwnedByTarget::QualifiedColumnNameRef(column)) = it.owned_by_target()
        && let Some(path) = column.path_ref()
        && path.qualifier().is_none()
        && path
            .segment()
            .is_some_and(|segment| ast::normalize_name_node(segment.syntax()) != "none")
    {
        acc.push(SyntaxError::new(
            "expected a table-qualified column name or `none`",
            column.syntax().text_range(),
        ));
    }
}

fn validate_cluster_legacy(it: &ast::ClusterLegacy, acc: &mut Vec<SyntaxError>) {
    if let Some(qualifier) = it
        .index_ref()
        .and_then(|index| index.path_ref())
        .and_then(|path| path.qualifier())
    {
        acc.push(SyntaxError::new(
            "index name cannot be qualified",
            qualifier.syntax().text_range(),
        ));
    }
}

fn validate_new_role(role: Option<ast::Role>, acc: &mut Vec<SyntaxError>) {
    let Some(role) = role else {
        return;
    };
    let Some(token) = role.syntax().first_token() else {
        return;
    };
    let message = match token.kind() {
        CURRENT_ROLE_KW | CURRENT_USER_KW | SESSION_USER_KW | USER_KW => {
            format!("`{}` cannot be used as a role name", token.text())
        }
        _ => {
            let name = ast::normalize_name_node(role.syntax());
            if !matches!(name.as_ref(), "none" | "public") {
                return;
            }
            format!("role name `{name}` is reserved")
        }
    };
    acc.push(SyntaxError::new(message, role.syntax().text_range()));
}

const ROLE_OPTION_NAMES: &[&str] = &[
    "superuser",
    "nosuperuser",
    "createrole",
    "nocreaterole",
    "replication",
    "noreplication",
    "createdb",
    "nocreatedb",
    "login",
    "nologin",
    "bypassrls",
    "nobypassrls",
    "noinherit",
];

fn validate_role_option_list(list: &ast::RoleOptionList, acc: &mut Vec<SyntaxError>) {
    let parent = list.syntax().parent();
    let alter_all = parent
        .clone()
        .and_then(ast::AlterRole::cast)
        .and_then(|it| it.all_token())
        .or_else(|| {
            parent
                .clone()
                .and_then(ast::AlterUser::cast)
                .and_then(|it| it.all_token())
        });
    if let Some(all) = alter_all {
        acc.push(SyntaxError::new(
            "role options cannot be used with `all`",
            all.text_range(),
        ));
    }
    let is_alter = parent.is_some_and(|it| matches!(it.kind(), ALTER_ROLE | ALTER_USER));
    for option in list.role_options() {
        let message = match &option {
            ast::RoleOption::RoleOptionGeneric(_) => {
                let name = ast::normalize_name_node(option.syntax());
                if ROLE_OPTION_NAMES.contains(&name.as_ref()) {
                    continue;
                }
                format!("unknown role option `{name}`")
            }
            ast::RoleOption::RoleOptionAdmin(_)
            | ast::RoleOption::RoleOptionInGroup(_)
            | ast::RoleOption::RoleOptionInRole(_)
            | ast::RoleOption::RoleOptionRole(_)
            | ast::RoleOption::RoleOptionSysid(_) => {
                if !is_alter {
                    continue;
                }
                "this role option is only allowed when creating a role".to_string()
            }
            ast::RoleOption::RoleOptionConnectionLimit(_)
            | ast::RoleOption::RoleOptionEncryptedPassword(_)
            | ast::RoleOption::RoleOptionInherit(_)
            | ast::RoleOption::RoleOptionPassword(_)
            | ast::RoleOption::RoleOptionUser(_)
            | ast::RoleOption::RoleOptionValidUntil(_) => continue,
        };
        acc.push(SyntaxError::new(message, option.syntax().text_range()));
    }
}

fn validate_function_name(name: &ast::FunctionName, acc: &mut Vec<SyntaxError>) {
    let Some(path) = name.path() else {
        return;
    };
    if path.qualifier().is_some() {
        return;
    }
    let Some(token) = path.syntax().first_token() else {
        return;
    };
    if is_col_name_keyword(token.kind()) || is_reserved_keyword(token.kind()) {
        acc.push(SyntaxError::new(
            format!("invalid function name `{}`", token.text()),
            token.text_range(),
        ));
    }
}

fn validate_tablesample_clause(clause: &ast::TablesampleClause, acc: &mut Vec<SyntaxError>) {
    let Some(call) = clause.call_expr() else {
        return;
    };
    if let Some(name_ref) = call.expr().and_then(|expr| expr.as_name_ref())
        && let Some(token) = name_ref.syntax().first_token()
        && (is_col_name_keyword(token.kind()) || is_reserved_keyword(token.kind()))
    {
        acc.push(SyntaxError::new(
            format!("unknown sampling method `{}`", token.text()),
            token.text_range(),
        ));
    }
    if let Some(arg_list) = call.arg_list()
        && arg_list.args().next().is_none()
    {
        acc.push(SyntaxError::new(
            "expected at least one argument",
            arg_list.syntax().text_range(),
        ));
    }
}

fn validate_path_type(ty: &ast::PathType, acc: &mut Vec<SyntaxError>) {
    let Some(segment) = ty.path_ref().and_then(|it| it.unqualified_segment()) else {
        return;
    };
    let Some(token) = segment.syntax().first_token() else {
        return;
    };
    let kind = token.kind();
    if let Some(arg_list) = ty.arg_list() {
        validate_keyword_type_args(&token, &arg_list, acc);
    }
    let is_type_keyword = matches!(
        kind,
        BIGINT_KW
            | BIT_KW
            | BOOLEAN_KW
            | CHAR_KW
            | CHARACTER_KW
            | DEC_KW
            | DECIMAL_KW
            | FLOAT_KW
            | INT_KW
            | INTEGER_KW
            | INTERVAL_KW
            | JSON_KW
            | NCHAR_KW
            | NONE_KW
            | NUMERIC_KW
            | REAL_KW
            | SMALLINT_KW
            | TIME_KW
            | TIMESTAMP_KW
            | VARCHAR_KW
    );
    if is_type_keyword || !(is_col_name_keyword(kind) || is_reserved_keyword(kind)) {
        return;
    }
    acc.push(SyntaxError::new(
        format!("invalid type name `{}`", token.text()),
        token.text_range(),
    ));
}

fn validate_keyword_type_args(
    token: &SyntaxToken,
    arg_list: &ast::ArgList,
    acc: &mut Vec<SyntaxError>,
) {
    match token.kind() {
        BIGINT_KW | BOOLEAN_KW | INT_KW | INTEGER_KW | JSON_KW | REAL_KW | SMALLINT_KW => {
            acc.push(SyntaxError::new(
                format!("`{}` does not take type modifiers", token.text()),
                arg_list.syntax().text_range(),
            ));
        }
        FLOAT_KW => {
            let mut args = arg_list.args();
            if let (Some(arg), None) = (args.next(), args.next())
                && let Some(ast::FuncArgExpr::Expr(ast::Expr::Literal(lit))) = arg.func_arg_expr()
                && let Some(precision) = lit.integer_value_u64()
                && !(1..=53).contains(&precision)
            {
                acc.push(SyntaxError::new(
                    "`float` precision must be between 1 and 53",
                    lit.syntax().text_range(),
                ));
            }
        }
        _ => (),
    }
}

fn validate_alter_set_statistics(it: &ast::AlterSetStatistics, acc: &mut Vec<SyntaxError>) {
    if let Some(literal) = it.literal()
        && let Some(number) = literal.integer_value_u64()
        && !(1..=32767).contains(&number)
    {
        acc.push(SyntaxError::new(
            "column number must be between 1 and 32767",
            literal.syntax().text_range(),
        ));
    }
}

fn validate_set_time_zone(it: &ast::SetTimeZone, acc: &mut Vec<SyntaxError>) {
    if let Some(qualifier) = it.cast_expr().and_then(|cast| cast.interval_qualifier()) {
        let valid = match &qualifier {
            ast::IntervalQualifier::IntervalHour(it) => it.day_token().is_none(),
            ast::IntervalQualifier::IntervalMinute(it) => it.day_token().is_none(),
            ast::IntervalQualifier::IntervalDay(_)
            | ast::IntervalQualifier::IntervalMonth(_)
            | ast::IntervalQualifier::IntervalSecond(_)
            | ast::IntervalQualifier::IntervalYear(_) => false,
        };
        if !valid {
            acc.push(SyntaxError::new(
                "time zone interval must be `hour`, `minute`, or `hour to minute`",
                qualifier.syntax().text_range(),
            ));
        }
        return;
    }
    let Some(ast::ConfigValue::ConfigValueName(name)) = it.config_value() else {
        return;
    };
    let Some(token) = name.syntax().first_token() else {
        return;
    };
    if token.kind() == IDENT {
        return;
    }
    acc.push(
        SyntaxError::new(
            format!("invalid time zone `{}`", token.text()),
            token.text_range(),
        )
        .with_help("use a string literal"),
    );
}

fn validate_config_parameter_ref(it: &ast::ConfigParameterRef, acc: &mut Vec<SyntaxError>) {
    let Some(path) = it.path_ref() else {
        return;
    };
    let Some(token) = path
        .segments()
        .next()
        .and_then(|it| it.syntax().first_token())
    else {
        return;
    };
    if is_reserved_keyword(token.kind()) || is_type_func_name_keyword(token.kind()) {
        acc.push(SyntaxError::new(
            format!("`{}` is a reserved keyword", token.text()),
            token.text_range(),
        ));
    }
}

fn validate_call_expr(call_expr: &ast::CallExpr, acc: &mut Vec<SyntaxError>) {
    validate_sub_type_fn(call_expr, acc);
    if let Some(arg_list) = call_expr.arg_list() {
        validate_variadic_arg_last(&arg_list, acc);
        if call_expr.within_clause().is_some() {
            validate_within_group_args(&arg_list, acc);
        }
    }
    let Some(name_ref) = call_expr.expr().and_then(|expr| expr.as_name_ref()) else {
        return;
    };
    let Some(token) = name_ref.syntax().first_token() else {
        return;
    };
    if matches!(
        token.kind(),
        CURRENT_TIME_KW | CURRENT_TIMESTAMP_KW | LOCALTIME_KW | LOCALTIMESTAMP_KW
    ) && let Some(arg_list) = call_expr.arg_list()
        && arg_list.args().next().is_some()
    {
        validate_datetime_precision(&arg_list, acc);
        return;
    }
    if !is_col_name_keyword(token.kind()) && !is_reserved_keyword(token.kind()) {
        return;
    }
    let arg_count = call_expr.arg_list().map_or(0, |arg_list| {
        if arg_list.star_token().is_some() {
            1
        } else {
            arg_list.args().count()
        }
    });
    if matches!(
        token.kind(),
        COALESCE_KW | GREATEST_KW | GROUPING_KW | LEAST_KW | NULLIF_KW | XMLCONCAT_KW
    ) && let Some(arg_list) = call_expr.arg_list()
    {
        for variadic in arg_list.args().filter_map(|arg| arg.variadic_token()) {
            acc.push(SyntaxError::new(
                format!("`{}` does not accept `variadic` arguments", token.text()),
                variadic.text_range(),
            ));
        }
    }
    let message = match token.kind() {
        NULLIF_KW if arg_count != 2 => format!(
            "`nullif` takes 2 arguments but {arg_count} {} supplied",
            plural_supplied(arg_count)
        ),
        MERGE_ACTION_KW if arg_count != 0 => format!(
            "`merge_action` takes 0 arguments but {arg_count} {} supplied",
            plural_supplied(arg_count)
        ),
        COALESCE_KW | GREATEST_KW | GROUPING_KW | LEAST_KW | XMLCONCAT_KW if arg_count == 0 => {
            format!(
                "`{}` takes at least 1 argument but 0 arguments were supplied",
                token.text()
            )
        }
        COALESCE_KW | GRAPH_TABLE_KW | GREATEST_KW | GROUPING_KW | LEAST_KW | MERGE_ACTION_KW
        | NULLIF_KW | XMLCONCAT_KW => return,
        // `current_time` and `current_time(0)` both valid
        CURRENT_TIME_KW | CURRENT_TIMESTAMP_KW | LOCALTIME_KW | LOCALTIMESTAMP_KW
            if arg_count == 0 =>
        {
            format!("`{}` requires a precision inside parentheses", token.text())
        }
        CURRENT_TIME_KW | CURRENT_TIMESTAMP_KW | LOCALTIME_KW | LOCALTIMESTAMP_KW => return,
        _ => format!("invalid function name `{}`", token.text()),
    };
    acc.push(SyntaxError::new(message, token.text_range()));
}

fn validate_within_group_args(arg_list: &ast::ArgList, acc: &mut Vec<SyntaxError>) {
    if let Some(order_by) = arg_list.args().find_map(|arg| arg.order_by_clause()) {
        acc.push(SyntaxError::new(
            "`order by` cannot be used in the arguments with `within group`",
            order_by.syntax().text_range(),
        ));
    }
    if let Some(ast::AllOrDistinct::Distinct(distinct)) = arg_list.all_or_distinct() {
        acc.push(SyntaxError::new(
            "`distinct` cannot be used with `within group`",
            distinct.syntax().text_range(),
        ));
    }
    if let Some(variadic) = arg_list.args().find_map(|arg| arg.variadic_token()) {
        acc.push(SyntaxError::new(
            "`variadic` cannot be used with `within group`",
            variadic.text_range(),
        ));
    }
}

fn validate_variadic_arg_last(arg_list: &ast::ArgList, acc: &mut Vec<SyntaxError>) {
    let mut args = arg_list.args().peekable();
    while let Some(arg) = args.next() {
        if args.peek().is_some()
            && let Some(variadic) = arg.variadic_token()
        {
            acc.push(SyntaxError::new(
                "`variadic` argument must be the last argument",
                variadic.text_range(),
            ));
        }
    }
}

fn validate_datetime_precision(arg_list: &ast::ArgList, acc: &mut Vec<SyntaxError>) {
    if !is_integer_precision(arg_list) {
        acc.push(SyntaxError::new(
            "expected integer precision",
            arg_list.syntax().text_range(),
        ));
    }
}

fn is_integer_precision(arg_list: &ast::ArgList) -> bool {
    let mut args = arg_list.args();
    let Some(arg) = args.next() else {
        return false;
    };
    if args.next().is_some() || arg.variadic_token().is_some() || arg.order_by_clause().is_some() {
        return false;
    }
    let Some(ast::FuncArgExpr::Expr(ast::Expr::Literal(lit))) = arg.func_arg_expr() else {
        return false;
    };
    let Some(value) = lit.integer_value_u64() else {
        return false;
    };
    i32::try_from(value).is_ok()
}

fn validate_sub_type_fn(call_expr: &ast::CallExpr, acc: &mut Vec<SyntaxError>) {
    let token = call_expr
        .any_fn()
        .and_then(|it| it.any_token())
        .or_else(|| call_expr.some_fn().and_then(|it| it.some_token()))
        .or_else(|| call_expr.all_fn().and_then(|it| it.all_token()));
    let Some(token) = token else {
        return;
    };
    let is_rhs = call_expr
        .syntax()
        .parent()
        .and_then(ast::BinExpr::cast)
        .and_then(|bin_expr| bin_expr.rhs())
        .is_some_and(|rhs| rhs.syntax() == call_expr.syntax());
    if !is_rhs {
        acc.push(SyntaxError::new(
            format!("`{}` must follow an operator", token.text()),
            token.text_range(),
        ));
    }
}

fn validate_relation_from_item(item: &ast::RelationFromItem, acc: &mut Vec<SyntaxError>) {
    if let Some(lateral) = item.lateral_token() {
        acc.push(SyntaxError::new(
            "`lateral` cannot be used with a bare relation",
            lateral.text_range(),
        ));
    }
    if item.only_token().is_some()
        && let Some(star) = item.star_token()
    {
        acc.push(
            SyntaxError::new("`only` and `*` cannot be used together", star.text_range())
                .with_help("remove the `*`"),
        );
    }
}

fn validate_paren_from_item(item: &ast::ParenFromItem, acc: &mut Vec<SyntaxError>) {
    if item.only_token().is_some()
        && let Some(lateral) = item.lateral_token()
    {
        acc.push(SyntaxError::new(
            "`lateral` cannot be used with a bare relation",
            lateral.text_range(),
        ));
    }

    let invalid_parenthesized_table_ref = if let Some(paren_select) = item.paren_select() {
        paren_select.select().is_none()
    } else if let Some(paren_expr) = item.paren_expr() {
        match paren_expr.from_list_item() {
            Some(ast::FromListItem::JoinExpr(_)) => false,
            Some(ast::FromListItem::FromItem(ast::FromItem::RelationFromItem(_)))
                if item.only_token().is_some() =>
            {
                false
            }
            Some(ast::FromListItem::FromItem(ast::FromItem::ParenFromItem(item))) => {
                !paren_from_item_contains_join(&item)
            }
            Some(ast::FromListItem::FromItem(_)) => true,
            None => false,
        }
    } else {
        false
    };
    if invalid_parenthesized_table_ref {
        acc.push(SyntaxError::new(
            "`from` items cannot be parenthesized",
            item.syntax().text_range(),
        ));
    }

    let Some(alias) = item.alias() else {
        return;
    };
    if item
        .syntax()
        .parent()
        .is_some_and(|parent| parent.kind() == PAREN_SELECT)
    {
        acc.push(SyntaxError::new(
            "a subquery alias must follow all closing parentheses",
            alias.syntax().text_range(),
        ));
    }
}

fn paren_from_item_contains_join(item: &ast::ParenFromItem) -> bool {
    if item.alias().is_some() {
        return false;
    }
    let Some(paren_expr) = item.paren_expr() else {
        return false;
    };
    match paren_expr.from_list_item() {
        Some(ast::FromListItem::JoinExpr(_)) => true,
        Some(ast::FromListItem::FromItem(ast::FromItem::ParenFromItem(item))) => {
            paren_from_item_contains_join(&item)
        }
        Some(ast::FromListItem::FromItem(_)) | None => false,
    }
}

fn validate_atomic_body(it: &ast::AtomicBody, acc: &mut Vec<SyntaxError>) {
    for option in it.routine_body_stmts() {
        let ast::RoutineBodyStmt::Stmt(stmt) = option else {
            continue;
        };
        let syntax = stmt.syntax();
        match syntax.kind() {
            EMPTY_STMT => continue,
            SELECT | SELECT_INTO | COMPOUND_SELECT | PAREN_SELECT | VALUES | TABLE | INSERT
            | UPDATE | DELETE | MERGE => (),
            _ => {
                if let Some(token) = syntax.first_token() {
                    acc.push(
                        SyntaxError::new(
                            "this statement is not allowed in `begin atomic`",
                            token.text_range(),
                        )
                        .with_help(
                            "only `select`, `insert`, `update`, `delete`, and `merge` are allowed",
                        ),
                    );
                }
            }
        }
        let ends_with_semi = syntax.last_token().is_some_and(|t| t.kind() == SEMICOLON);
        if ends_with_semi {
            continue;
        }
        acc.push(missing_semicolon(syntax, "statement"));
    }
}

// -- err
// declare x U&"tbl" UESCAPE '!'%type;
// declare x U&"tbl" UESCAPE '!'%rowtype;
fn validate_rule_stmt_list(it: &ast::RuleStmtList, acc: &mut Vec<SyntaxError>) {
    let mut stmts = it.rule_stmts().peekable();
    while let Some(stmt) = stmts.next() {
        let syntax = stmt.syntax();
        if stmts.peek().is_none() {
            continue;
        }
        let ends_with_semi = syntax.last_token().is_some_and(|t| t.kind() == SEMICOLON);
        if ends_with_semi {
            continue;
        }
        acc.push(missing_semicolon(syntax, "statement"));
    }
}

pub(crate) fn missing_semicolon(node: &SyntaxNode, after: &str) -> SyntaxError {
    SyntaxError::new(
        format!("expected `;` after {after}"),
        TextRange::empty(node.text_range().end()),
    )
}

fn validate_source_file(it: &ast::SourceFile, acc: &mut Vec<SyntaxError>) {
    let mut stmts = it.stmts().peekable();
    while let Some(stmt) = stmts.next() {
        let syntax = stmt.syntax();
        if syntax.kind() == EMPTY_STMT {
            continue;
        }
        let Some(next) = stmts.peek() else {
            continue;
        };
        let ends_with_semi = syntax.last_token().is_some_and(|t| t.kind() == SEMICOLON);
        let ends_with_psql_command =
            std::iter::successors(syntax.next_sibling(), |node| node.next_sibling())
                .map_while(ast::PsqlCommand::cast)
                .any(|command| command.psql_terminator_text_token().is_some());
        if ends_with_semi || ends_with_psql_command || next.syntax().kind() == EMPTY_STMT {
            continue;
        }
        acc.push(missing_semicolon(syntax, "statement"));
    }
}

fn validate_select_clause(clause: &ast::SelectClause, acc: &mut Vec<SyntaxError>) {
    let Some(ast::SelectQuantifier::DistinctClause(distinct)) = clause.select_quantifier() else {
        return;
    };
    if clause.target_list().is_none() {
        acc.push(SyntaxError::new(
            "expected target after `select distinct`",
            distinct.syntax().text_range(),
        ));
    }
}

fn validate_tail_clauses(
    clauses: impl Iterator<Item = ast::SelectTailClause>,
    acc: &mut Vec<SyntaxError>,
) {
    let mut has_limit = false;
    let mut has_offset = false;
    for clause in clauses {
        let (seen, message) = match &clause {
            ast::SelectTailClause::LimitClause(_) | ast::SelectTailClause::FetchClause(_) => {
                (&mut has_limit, "multiple `limit` clauses are not allowed")
            }
            ast::SelectTailClause::OffsetClause(_) => {
                (&mut has_offset, "multiple `offset` clauses are not allowed")
            }
            ast::SelectTailClause::LockingClause(_) | ast::SelectTailClause::OrderByClause(_) => {
                continue;
            }
        };
        if *seen {
            acc.push(SyntaxError::new(message, clause.syntax().text_range()));
        }
        *seen = true;
    }
}

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)]
struct SelectOptions {
    order_by: bool,
    limit: bool,
    offset: bool,
    skip_locked: bool,
}

impl SelectOptions {
    fn add_tail_clauses(&mut self, clauses: impl Iterator<Item = ast::SelectTailClause>) {
        for clause in clauses {
            match clause {
                ast::SelectTailClause::OrderByClause(_) => self.order_by = true,
                ast::SelectTailClause::LimitClause(_) | ast::SelectTailClause::FetchClause(_) => {
                    self.limit = true;
                }
                ast::SelectTailClause::OffsetClause(_) => self.offset = true,
                ast::SelectTailClause::LockingClause(locking) => {
                    if let Some(ast::LockWait::SkipLocked(_)) = locking.lock_wait() {
                        self.skip_locked = true;
                    }
                }
            }
        }
    }
}

fn select_options(select: &ast::SelectVariant) -> SelectOptions {
    let mut options = SelectOptions::default();
    match select {
        ast::SelectVariant::Select(it) => options.add_tail_clauses(it.tail_clauses()),
        ast::SelectVariant::SelectInto(it) => options.add_tail_clauses(it.tail_clauses()),
        ast::SelectVariant::CompoundSelect(it) => options.add_tail_clauses(it.tail_clauses()),
        ast::SelectVariant::Table(it) => options.add_tail_clauses(it.tail_clauses()),
        ast::SelectVariant::Values(it) => options.add_tail_clauses(it.tail_clauses()),
        ast::SelectVariant::ParenSelect(it) => {
            if let Some(inner) = it.select() {
                options = select_options(&inner);
            }
            options.add_tail_clauses(it.tail_clauses());
        }
    }
    options
}

fn validate_with_ties(select: &ast::SelectVariant, acc: &mut Vec<SyntaxError>) {
    let tail_clauses = match select {
        ast::SelectVariant::Select(it) => it.tail_clauses(),
        ast::SelectVariant::SelectInto(it) => it.tail_clauses(),
        ast::SelectVariant::CompoundSelect(it) => it.tail_clauses(),
        ast::SelectVariant::Table(it) => it.tail_clauses(),
        ast::SelectVariant::Values(it) => it.tail_clauses(),
        ast::SelectVariant::ParenSelect(it) => it.tail_clauses(),
    };
    let Some(with_ties) = tail_clauses.into_iter().find_map(|clause| match clause {
        ast::SelectTailClause::FetchClause(fetch) => match fetch.fetch_quantity()? {
            ast::FetchQuantity::WithTies(with_ties) => Some(with_ties),
            ast::FetchQuantity::FetchOnly(_) => None,
        },
        ast::SelectTailClause::LimitClause(_)
        | ast::SelectTailClause::LockingClause(_)
        | ast::SelectTailClause::OffsetClause(_)
        | ast::SelectTailClause::OrderByClause(_) => None,
    }) else {
        return;
    };
    let options = select_options(select);
    if !options.order_by {
        acc.push(SyntaxError::new(
            "`with ties` requires an `order by` clause",
            with_ties.syntax().text_range(),
        ));
    }
    if options.skip_locked {
        acc.push(SyntaxError::new(
            "`with ties` cannot be used with `skip locked`",
            with_ties.syntax().text_range(),
        ));
    }
}

fn select_has_with(select: &ast::SelectVariant) -> bool {
    match select {
        ast::SelectVariant::Select(it) => it.with_clause().is_some(),
        ast::SelectVariant::SelectInto(it) => it.with_clause().is_some(),
        ast::SelectVariant::CompoundSelect(it) => it.with_clause().is_some(),
        ast::SelectVariant::Table(it) => it.with_clause().is_some(),
        ast::SelectVariant::Values(it) => it.with_clause().is_some(),
        ast::SelectVariant::ParenSelect(it) => {
            it.with_clause().is_some() || it.select().is_some_and(|inner| select_has_with(&inner))
        }
    }
}

fn validate_paren_select_options(it: &ast::ParenSelect, acc: &mut Vec<SyntaxError>) {
    let Some(inner) = it.select() else {
        return;
    };
    if select_has_with(&inner)
        && let Some(with_clause) = it.with_clause()
    {
        acc.push(SyntaxError::new(
            "multiple `with` clauses are not allowed",
            with_clause.syntax().text_range(),
        ));
    }
    let inner = select_options(&inner);
    for clause in it.tail_clauses() {
        let (repeated, message) = match &clause {
            ast::SelectTailClause::OrderByClause(_) => (
                inner.order_by,
                "multiple `order by` clauses are not allowed",
            ),
            ast::SelectTailClause::LimitClause(_) | ast::SelectTailClause::FetchClause(_) => {
                (inner.limit, "multiple `limit` clauses are not allowed")
            }
            ast::SelectTailClause::OffsetClause(_) => {
                (inner.offset, "multiple `offset` clauses are not allowed")
            }
            ast::SelectTailClause::LockingClause(_) => continue,
        };
        if repeated {
            acc.push(SyntaxError::new(message, clause.syntax().text_range()));
        }
    }
}

fn validate_select(it: &ast::Select, acc: &mut Vec<SyntaxError>) {
    let parent_kind = it.syntax().parent().map(|parent| parent.kind());
    if parent_kind == Some(TUPLE_EXPR) {
        let message = if it
            .select_clause()
            .is_some_and(|clause| clause.target_list().is_none())
        {
            "expected target after `select`"
        } else {
            "subqueries in tuple expressions must be parenthesized"
        };
        acc.push(SyntaxError::new(message, it.syntax().text_range()));
    }

    if parent_kind == Some(PAREN_EXPR)
        && it
            .select_clause()
            .is_none_or(|clause| clause.target_list().is_none())
    {
        acc.push(SyntaxError::new(
            "expected target after `select`",
            it.syntax().text_range(),
        ));
    }

    let Some(from_clause) = it.from_clause() else {
        return;
    };
    if let Some(select_clause) = it.select_clause() {
        if from_clause.syntax().text_range().end() <= select_clause.syntax().text_range().start() {
            // Postgres dialect doesn't support leading from clauses, e.g., `from t select c`
            acc.push(
                SyntaxError::new(
                    "leading `from` clauses are not supported",
                    from_clause.syntax().text_range(),
                )
                .with_help("move the `from` clause after the select list"),
            );
        }
    } else {
        // Postgres dialect doesn't support missing select clauses, e.g., `from t`
        acc.push(SyntaxError::new(
            "expected `select`, found `from`",
            TextRange::empty(from_clause.syntax().text_range().start()),
        ));
    }
}

fn validate_storage_mode(mode: &ast::StorageMode, acc: &mut Vec<SyntaxError>) {
    let mode_name = ast::normalize_name_node(mode.syntax());
    if !["plain", "external", "extended", "main", "default"]
        .iter()
        .any(|valid_mode| mode_name.eq_ignore_ascii_case(valid_mode))
    {
        acc.push(SyntaxError::new(
            "expected `plain`, `external`, `extended`, `main`, or `default`",
            mode.syntax().text_range(),
        ));
    }
}

fn validate_type_modifiers(ty: &ast::Type, acc: &mut Vec<SyntaxError>) {
    let Some(arg_list) = ty.arg_list() else {
        return;
    };

    for arg in arg_list.args() {
        if arg.variadic_token().is_some() {
            acc.push(SyntaxError::new(
                "type modifiers must be simple constants or identifiers",
                arg.syntax().text_range(),
            ));
            continue;
        }
        let arg_expr = arg.func_arg_expr();
        if let Some(ast::FuncArgExpr::NamedArg(named_arg)) = &arg_expr {
            acc.push(SyntaxError::new(
                "type modifier cannot have parameter name",
                named_arg.syntax().text_range(),
            ));
            continue;
        }
        if let Some(order_by) = arg.order_by_clause() {
            acc.push(SyntaxError::new(
                "type modifier cannot have `order by`",
                order_by.syntax().text_range(),
            ));
            continue;
        }
        let Some(ast::FuncArgExpr::Expr(expr)) = arg_expr else {
            continue;
        };
        if !is_simple_type_modifier(&expr) {
            acc.push(SyntaxError::new(
                "type modifiers must be simple constants or identifiers",
                expr.syntax().text_range(),
            ));
        }
    }
}

fn validate_length_type_modifiers(ty: &ast::Type, acc: &mut Vec<SyntaxError>) {
    let arg_list = match ty {
        ast::Type::BitType(it) => it.arg_list(),
        ast::Type::BitVaryingType(it) => it.arg_list(),
        ast::Type::CharacterType(it) => it.arg_list(),
        ast::Type::VarcharType(it) => it.arg_list(),
        ast::Type::ArrayType(_)
        | ast::Type::DoubleType(_)
        | ast::Type::IntervalType(_)
        | ast::Type::PathType(_)
        | ast::Type::SetofType(_)
        | ast::Type::TimeType(_)
        | ast::Type::TimestampType(_) => None,
    };
    for arg in arg_list.iter().flat_map(|arg_list| arg_list.args()).skip(1) {
        acc.push(SyntaxError::new(
            "expected at most 1 type modifier",
            arg.syntax().text_range(),
        ));
    }
}

fn is_simple_type_modifier(expr: &ast::Expr) -> bool {
    match expr {
        ast::Expr::Literal(literal) => matches!(
            literal.kind(),
            Some(
                LitKind::DollarQuotedString(_)
                    | LitKind::EscString(_)
                    | LitKind::IntNumber(_)
                    | LitKind::NumericNumber(_)
                    | LitKind::String(_)
                    | LitKind::UnicodeEscString(_)
            )
        ),
        ast::Expr::NameRef(_) => true,
        ast::Expr::PrefixExpr(prefix) => {
            matches!(prefix.op(), Some(PrefixOp::Minus(_)))
                && prefix.expr().is_some_and(|expr| {
                    matches!(
                        expr,
                        ast::Expr::Literal(ref literal)
                            if matches!(
                                literal.kind(),
                                Some(LitKind::IntNumber(_) | LitKind::NumericNumber(_))
                            )
                    )
                })
        }
        ast::Expr::ArrayExpr(_)
        | ast::Expr::BetweenExpr(_)
        | ast::Expr::BinExpr(_)
        | ast::Expr::CallExpr(_)
        | ast::Expr::CaseExpr(_)
        | ast::Expr::CastExpr(_)
        | ast::Expr::Collate(_)
        | ast::Expr::FieldExpr(_)
        | ast::Expr::IndexExpr(_)
        | ast::Expr::ParenExpr(_)
        | ast::Expr::PostfixExpr(_)
        | ast::Expr::SliceExpr(_)
        | ast::Expr::TupleExpr(_) => false,
    }
}

fn validate_select_into(it: &ast::SelectInto, acc: &mut Vec<SyntaxError>) {
    for (child, ancestor) in it.syntax().ancestors().zip(it.syntax().ancestors().skip(1)) {
        let kind = ancestor.kind();
        if ast::ParenSelect::can_cast(kind) {
            continue;
        } else if let Some(compound_select) = ast::CompoundSelect::cast(ancestor) {
            if compound_select
                .lhs()
                .is_some_and(|lhs| lhs.syntax() == &child)
            {
                continue;
            }
            acc.push(SyntaxError::new(
                "`into` is only allowed in the first `select` of a `union`, `intersect`, or `except`",
                it.syntax().text_range(),
            ));
            return;
        } else if ast::Explain::can_cast(kind)
            || ast::Prepare::can_cast(kind)
            || ast::SourceFile::can_cast(kind)
        {
            return;
        }

        acc.push(SyntaxError::new(
            "`select ... into` is only allowed in a top-level `select`",
            it.syntax().text_range(),
        ));
        return;
    }
}

fn validate_create_table(it: &ast::CreateTable, acc: &mut Vec<SyntaxError>) {
    if let Some(inherits) = it.inherits() {
        let message = if it.of_type().is_some() {
            Some("typed tables cannot use `inherits`")
        } else if it.partition_of().is_some() {
            Some("partitions cannot use `inherits`")
        } else {
            None
        };
        if let Some(message) = message {
            acc.push(SyntaxError::new(message, inherits.syntax().text_range()));
        }
    }
    let Some(arg_list) = it.table_arg_list() else {
        return;
    };
    if it.of_type().is_some() && arg_list.args().next().is_none() {
        acc.push(SyntaxError::new(
            "expected at least one column or constraint",
            arg_list.syntax().text_range(),
        ));
    }
    let type_required = it.partition_of().is_none() && it.of_type().is_none();
    validate_column_types(&arg_list, type_required, acc);
}

fn validate_create_foreign_table(it: &ast::CreateForeignTable, acc: &mut Vec<SyntaxError>) {
    let Some(arg_list) = it.table_arg_list() else {
        return;
    };
    validate_column_types(&arg_list, it.partition_of().is_none(), acc);
}

fn validate_create_table_as(it: &ast::CreateTableAs, acc: &mut Vec<SyntaxError>) {
    let Some(arg_list) = it.table_arg_list() else {
        return;
    };
    let mut args = arg_list.args().peekable();
    if args.peek().is_none() {
        acc.push(SyntaxError::new(
            "expected at least one column name",
            arg_list.syntax().text_range(),
        ));
    }
    for arg in args {
        let message = match &arg {
            ast::TableArg::Column(column) => {
                if column.ty().is_none() && column.clauses().next().is_none() {
                    continue;
                }
                "`create table as` columns cannot have types or constraints"
            }
            ast::TableArg::LikeClause(_) | ast::TableArg::TableConstraint(_) => {
                "expected column name"
            }
        };
        acc.push(SyntaxError::new(message, arg.syntax().text_range()));
    }
}

fn validate_composite_field_def(it: &ast::CompositeFieldDef, acc: &mut Vec<SyntaxError>) {
    if let Some(name) = it.name()
        && it.ty().is_none()
    {
        let end = name.syntax().text_range().end();
        acc.push(SyntaxError::new(
            format!("missing type for attribute `{}`", name.syntax().text()),
            TextRange::new(end, end),
        ));
    }
}

fn validate_array_bound(it: &ast::ArrayBound, acc: &mut Vec<SyntaxError>) {
    let Some(expr) = it.expr() else {
        return;
    };
    if let ast::Expr::Literal(lit) = &expr
        && matches!(lit.kind(), Some(LitKind::IntNumber(_)))
    {
        return;
    }
    acc.push(SyntaxError::new(
        "array bounds must be integer constants",
        expr.syntax().text_range(),
    ));
}

fn validate_column_types(
    arg_list: &ast::TableArgList,
    type_required: bool,
    acc: &mut Vec<SyntaxError>,
) {
    for arg in arg_list.args() {
        match arg {
            ast::TableArg::Column(column) => {
                if let Some(col_name) = column.name()
                    && type_required
                    && column.ty().is_none()
                {
                    let end = col_name.syntax().text_range().end();
                    acc.push(SyntaxError::new(
                        format!("missing type for column `{}`", col_name.syntax().text()),
                        TextRange::new(end, end),
                    ));
                }
            }
            ast::TableArg::LikeClause(_) => (),
            ast::TableArg::TableConstraint(_) => (),
        }
    }
}

enum LookingFor {
    OpenString,
    CloseString(TextSize, bool),
}
fn validate_literal(lit: &ast::Literal, acc: &mut Vec<SyntaxError>) {
    let mut state = LookingFor::OpenString;
    let mut maybe_errors = vec![];

    // Checking for string continuation issues, like comments between string
    // literals or missing new lines.
    for e in lit.syntax().children_with_tokens() {
        match e {
            squawk_rowan::NodeOrToken::Node(_) => {
                // not sure when this would occur
                state = LookingFor::OpenString;
            }
            squawk_rowan::NodeOrToken::Token(token) => {
                match state {
                    LookingFor::OpenString => {
                        if matches!(
                            token.kind(),
                            STRING
                                | ESC_STRING
                                | BIT_STRING
                                | HEX_STRING
                                | UNICODE_ESC_STRING
                                | NATIONAL_STRING
                        ) {
                            state = LookingFor::CloseString(token.text_range().end(), false);
                        }
                    }
                    LookingFor::CloseString(text_range_end, seen_new_line) => match token.kind() {
                        WHITESPACE => {
                            let seen_new_line = seen_new_line
                                || token.text().contains('\n')
                                || token.text().contains('\r');
                            state = LookingFor::CloseString(text_range_end, seen_new_line);
                        }
                        COMMENT if token.text().starts_with("--") => (),
                        COMMENT => {
                            maybe_errors.push(SyntaxError::new(
                                "comments between string literals are not allowed",
                                token.text_range(),
                            ));
                        }
                        STRING => {
                            // avoid warning twice for the same two string literals, so we check maybe_errors
                            if !seen_new_line && maybe_errors.is_empty() {
                                maybe_errors.push(SyntaxError::new(
                                    "expected new line or comma between string literals",
                                    TextRange::new(text_range_end, token.text_range().start()),
                                ));
                            }
                            acc.append(&mut maybe_errors);
                            state = LookingFor::CloseString(token.text_range().end(), false);
                        }
                        _ => {
                            maybe_errors.clear();
                            state = LookingFor::OpenString;
                        }
                    },
                }
            }
        }
    }

    validate_unicode_esc_string(lit, acc);
    validate_esc_string(lit, acc);
    validate_default_literal(lit, acc);
}

fn validate_esc_string(lit: &ast::Literal, acc: &mut Vec<SyntaxError>) {
    let Some(LitKind::EscString(_)) = lit.kind() else {
        return;
    };
    let lit_start = lit.syntax().text_range().start();
    let mut report = |range, err| acc.push(esc_str_error(err, offset_range(lit_start, range)));
    let mut validator = EscStrValidator::default();
    for element in lit.syntax().children_with_tokens() {
        let Some(token) = element.into_token() else {
            continue;
        };
        let (inner, prefix_len) = match token.kind() {
            ESC_STRING => (strip_prefixed_quotes(token.text(), ['e', 'E']), 2),
            STRING => (strip_quotes(token.text()), 1),
            _ => continue,
        };
        let Some(inner) = inner else {
            continue;
        };
        let inner_start = token.text_range().start() + TextSize::new(prefix_len);
        validator.part(inner, usize::from(inner_start - lit_start), &mut report);
    }
    validator.finish(&mut report);
}

fn esc_str_error(err: EscStrError, range: TextRange) -> SyntaxError {
    match err {
        EscStrError::Unicode(err) => unicode_esc_error(&err, range),
        EscStrError::InvalidUtf8 => SyntaxError::new("invalid UTF-8 byte sequence", range),
    }
}

fn validate_default_literal(lit: &ast::Literal, acc: &mut Vec<SyntaxError>) {
    if !matches!(lit.kind(), Some(LitKind::Default(_))) {
        return;
    }
    let node = lit.syntax();
    if is_valid_default_literal_position(node) {
        return;
    }
    acc.push(SyntaxError::new(
        "`default` is only allowed in `insert` values and `update` assignments",
        node.text_range(),
    ));
}

fn is_valid_default_literal_position(literal: &SyntaxNode) -> bool {
    for ancestor in literal.ancestors().skip(1) {
        match ancestor.kind() {
            // unwrap parens
            PAREN_EXPR => continue,
            SET_EXPR => return true,
            ROW => return is_row_in_insert_values(&ancestor),
            _ => return false,
        }
    }
    false
}

fn is_row_in_insert_values(row: &SyntaxNode) -> bool {
    // row_list
    row.parent()
        // values
        .and_then(|n| n.parent())
        // insert / merge_insert
        .and_then(|n| n.parent())
        .is_some_and(|p| matches!(p.kind(), INSERT | MERGE_INSERT))
}

fn validate_set_column_list(list: &ast::SetColumnList, acc: &mut Vec<SyntaxError>) {
    if list.set_columns().next().is_none() {
        acc.push(SyntaxError::new(
            "expected at least one column assignment after `set`",
            list.syntax().text_range(),
        ));
    }
}

fn validate_to_config_value(it: &ast::ToConfigValue, acc: &mut Vec<SyntaxError>) {
    if it.default_token().is_none() && it.config_values().next().is_none() {
        acc.push(SyntaxError::new(
            "expected `default`, string, identifier, number, or list of values",
            it.syntax().text_range(),
        ));
    }
    if it.config_values().nth(1).is_none() {
        return;
    }
    for value in it.config_values() {
        if let ast::ConfigValue::Literal(lit) = &value
            && matches!(lit.kind(), Some(LitKind::Null(_)))
        {
            acc.push(SyntaxError::new(
                "`null` cannot be used in a list of values",
                lit.syntax().text_range(),
            ));
        }
    }
}

fn validate_set_single_column(it: &ast::SetSingleColumn, acc: &mut Vec<SyntaxError>) {
    let Some(set_expr) = it.set_expr() else {
        return;
    };
    if set_expr.default_token().is_none() {
        return;
    }
    let Some(column_target) = it.column_target() else {
        return;
    };
    let Some(accessor) = column_target.accessors().next() else {
        return;
    };
    let message = match accessor {
        ast::Accessor::FieldAccessor(_) => "cannot set a subfield to `default`",
        ast::Accessor::IndexAccessor(_) | ast::Accessor::SliceAccessor(_) => {
            "cannot set an array element to `default`"
        }
    };
    acc.push(SyntaxError::new(
        message,
        column_target.syntax().text_range(),
    ));
}

fn validate_unicode_esc_string(lit: &ast::Literal, acc: &mut Vec<SyntaxError>) {
    let mut unicode_esc = None;
    let mut continuations: Vec<SyntaxToken> = vec![];
    let mut seen_uescape = false;
    let mut escape_char = '\\';
    for e in lit.syntax().children_with_tokens() {
        let Some(token) = e.into_token() else {
            continue;
        };
        match token.kind() {
            UNICODE_ESC_STRING => unicode_esc = Some(token),
            UESCAPE_KW => seen_uescape = true,
            STRING if seen_uescape => {
                escape_char = match uescape_char(token.text()) {
                    Some(ch) => ch,
                    None => {
                        acc.push(SyntaxError::new(
                            "invalid Unicode escape character",
                            token.text_range(),
                        ));
                        return;
                    }
                };
                break;
            }
            STRING if unicode_esc.is_some() => continuations.push(token),
            _ => (),
        }
    }
    let Some(token) = unicode_esc else {
        return;
    };
    let Some(inner) = token
        .text()
        .strip_prefix(['u', 'U'])
        .and_then(|s| s.strip_prefix("&'"))
        .and_then(|s| s.strip_suffix('\''))
    else {
        return;
    };
    let inner_start = token.text_range().start() + TextSize::new(3);
    escape_unicode_esc_str(inner, escape_char, |range, result| {
        if let Err(err) = result {
            acc.push(unicode_esc_error(&err, offset_range(inner_start, range)));
        }
    });
    for cont in continuations {
        let Some(cont_inner) = cont
            .text()
            .strip_prefix('\'')
            .and_then(|s| s.strip_suffix('\''))
        else {
            continue;
        };
        let cont_start = cont.text_range().start() + TextSize::new(1);
        escape_unicode_esc_str(cont_inner, escape_char, |range, result| {
            if let Err(err) = result {
                acc.push(unicode_esc_error(&err, offset_range(cont_start, range)));
            }
        });
    }
}

fn validate_unicode_esc_ident(token: &SyntaxToken, acc: &mut Vec<SyntaxError>) {
    let inner = token
        .text()
        .strip_prefix(['u', 'U'])
        .and_then(|s| s.strip_prefix("&\""))
        .and_then(|s| s.strip_suffix('"'));

    let mut escape_char = '\\';
    let mut uescape_token = None;
    let mut next = token.next_sibling_or_token();
    while let Some(element) = next {
        match element.kind() {
            WHITESPACE | COMMENT => (),
            UESCAPE_KW => uescape_token = element.as_token().cloned(),
            STRING if uescape_token.is_some() => {
                if inner.is_none() {
                    break;
                }
                if let Some(string_token) = element.as_token() {
                    escape_char = match uescape_char(string_token.text()) {
                        Some(ch) => ch,
                        None => {
                            acc.push(SyntaxError::new(
                                "invalid Unicode escape character",
                                string_token.text_range(),
                            ));
                            return;
                        }
                    };
                }
                break;
            }
            _ => break,
        }
        next = element.next_sibling_or_token();
    }

    let Some(inner) = inner else {
        if let Some(uescape_token) = uescape_token {
            acc.push(SyntaxError::new(
                "`uescape` can only follow a Unicode escape identifier",
                uescape_token.text_range(),
            ));
        }
        return;
    };

    let inner_start = token.text_range().start() + TextSize::new(3);
    escape_unicode_esc_str(inner, escape_char, |range, result| {
        if let Err(err) = result {
            acc.push(unicode_esc_error(&err, offset_range(inner_start, range)));
        }
    });
}

fn unicode_esc_error(err: &UnicodeEscError, range: TextRange) -> SyntaxError {
    let error = SyntaxError::new(err.to_string(), range);
    match err.help() {
        Some(help) => error.with_help(help),
        None => error,
    }
}

fn offset_range(start: TextSize, range: Range<usize>) -> TextRange {
    let begin = start + TextSize::try_from(range.start).unwrap();
    let end = start + TextSize::try_from(range.end).unwrap();
    TextRange::new(begin, end)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ComparisonKind {
    Relational,
    Pattern,
    Is,
}

impl ComparisonKind {
    fn from_bin_op(op: &ast::BinOp) -> Option<Self> {
        match op {
            ast::BinOp::Eq(_)
            | ast::BinOp::Neq(_)
            | ast::BinOp::Neqb(_)
            | ast::BinOp::LAngle(_)
            | ast::BinOp::RAngle(_)
            | ast::BinOp::Lteq(_)
            | ast::BinOp::Gteq(_) => Some(ComparisonKind::Relational),
            ast::BinOp::Like(_)
            | ast::BinOp::Ilike(_)
            | ast::BinOp::NotLike(_)
            | ast::BinOp::NotIlike(_)
            | ast::BinOp::SimilarTo(_)
            | ast::BinOp::NotSimilarTo(_) => Some(ComparisonKind::Pattern),
            ast::BinOp::Is(_)
            | ast::BinOp::IsNot(_)
            | ast::BinOp::IsDistinctFrom(_)
            | ast::BinOp::IsNotDistinctFrom(_) => Some(ComparisonKind::Is),
            ast::BinOp::And(_)
            | ast::BinOp::AtTimeZone(_)
            | ast::BinOp::Caret(_)
            | ast::BinOp::ColonColon(_)
            | ast::BinOp::ColonEq(_)
            | ast::BinOp::CustomOp(_)
            | ast::BinOp::Escape(_)
            | ast::BinOp::FatArrow(_)
            | ast::BinOp::In(_)
            | ast::BinOp::Minus(_)
            | ast::BinOp::NotIn(_)
            | ast::BinOp::OperatorCall(_)
            | ast::BinOp::Or(_)
            | ast::BinOp::Overlaps(_)
            | ast::BinOp::Percent(_)
            | ast::BinOp::Plus(_)
            | ast::BinOp::Slash(_)
            | ast::BinOp::Star(_) => None,
        }
    }

    fn from_postfix_op(op: &ast::PostfixOp) -> Option<Self> {
        match op {
            ast::PostfixOp::AtLocal(_) => None,
            ast::PostfixOp::IsDocument(_)
            | ast::PostfixOp::IsJson(_)
            | ast::PostfixOp::IsJsonArray(_)
            | ast::PostfixOp::IsJsonObject(_)
            | ast::PostfixOp::IsJsonScalar(_)
            | ast::PostfixOp::IsJsonValue(_)
            | ast::PostfixOp::IsNormalized(_)
            | ast::PostfixOp::IsNotDocument(_)
            | ast::PostfixOp::IsNotJson(_)
            | ast::PostfixOp::IsNotJsonArray(_)
            | ast::PostfixOp::IsNotJsonObject(_)
            | ast::PostfixOp::IsNotJsonScalar(_)
            | ast::PostfixOp::IsNotJsonValue(_)
            | ast::PostfixOp::IsNotNormalized(_)
            | ast::PostfixOp::IsNull(_)
            | ast::PostfixOp::NotNull(_) => Some(ComparisonKind::Is),
        }
    }
}

fn is_any_all_fn(expr: &ast::Expr) -> bool {
    matches!(
        expr,
        ast::Expr::CallExpr(call)
            if call.any_fn().is_some() || call.some_fn().is_some() || call.all_fn().is_some()
    )
}

fn operand_comparison_kind(expr: &ast::Expr) -> Option<ComparisonKind> {
    match expr {
        ast::Expr::BinExpr(bin_expr) => match bin_expr.op()? {
            ast::BinOp::IsDistinctFrom(_) | ast::BinOp::IsNotDistinctFrom(_) => {
                Some(ComparisonKind::Is)
            }
            op @ (ast::BinOp::Eq(_)
            | ast::BinOp::Neq(_)
            | ast::BinOp::Neqb(_)
            | ast::BinOp::LAngle(_)
            | ast::BinOp::RAngle(_)
            | ast::BinOp::Lteq(_)
            | ast::BinOp::Gteq(_)
            | ast::BinOp::Like(_)
            | ast::BinOp::Ilike(_)
            | ast::BinOp::NotLike(_)
            | ast::BinOp::NotIlike(_)
            | ast::BinOp::SimilarTo(_)
            | ast::BinOp::NotSimilarTo(_)) => {
                if bin_expr.rhs().is_some_and(|rhs| is_any_all_fn(&rhs)) {
                    None
                } else {
                    ComparisonKind::from_bin_op(&op)
                }
            }
            ast::BinOp::And(_)
            | ast::BinOp::AtTimeZone(_)
            | ast::BinOp::Caret(_)
            | ast::BinOp::ColonColon(_)
            | ast::BinOp::ColonEq(_)
            | ast::BinOp::CustomOp(_)
            | ast::BinOp::Escape(_)
            | ast::BinOp::FatArrow(_)
            | ast::BinOp::In(_)
            | ast::BinOp::Is(_)
            | ast::BinOp::IsNot(_)
            | ast::BinOp::Minus(_)
            | ast::BinOp::NotIn(_)
            | ast::BinOp::OperatorCall(_)
            | ast::BinOp::Or(_)
            | ast::BinOp::Overlaps(_)
            | ast::BinOp::Percent(_)
            | ast::BinOp::Plus(_)
            | ast::BinOp::Slash(_)
            | ast::BinOp::Star(_) => None,
        },
        ast::Expr::BetweenExpr(_) => Some(ComparisonKind::Pattern),
        ast::Expr::ArrayExpr(_)
        | ast::Expr::CallExpr(_)
        | ast::Expr::CaseExpr(_)
        | ast::Expr::CastExpr(_)
        | ast::Expr::Collate(_)
        | ast::Expr::FieldExpr(_)
        | ast::Expr::IndexExpr(_)
        | ast::Expr::Literal(_)
        | ast::Expr::NameRef(_)
        | ast::Expr::ParenExpr(_)
        | ast::Expr::PostfixExpr(_)
        | ast::Expr::PrefixExpr(_)
        | ast::Expr::SliceExpr(_)
        | ast::Expr::TupleExpr(_) => None,
    }
}

fn validate_compare_op(
    kind: ComparisonKind,
    operand: &ast::Expr,
    op_range: TextRange,
    acc: &mut Vec<SyntaxError>,
) {
    if operand_comparison_kind(operand) == Some(kind) {
        acc.push(
            SyntaxError::new("comparison operators cannot be chained", op_range)
                .with_help("wrap one side in parentheses"),
        );
    }
}

fn validate_bin_expr(bin_expr: &ast::BinExpr, acc: &mut Vec<SyntaxError>) {
    match bin_expr.op() {
        Some(ast::BinOp::In(_) | ast::BinOp::NotIn(_)) => validate_in_expr(bin_expr, acc),
        Some(ast::BinOp::Overlaps(_)) => validate_overlaps_expr(bin_expr, acc),
        Some(ast::BinOp::Escape(escape)) => validate_escape_expr(bin_expr, &escape, acc),
        Some(ast::BinOp::SimilarTo(_) | ast::BinOp::NotSimilarTo(_)) => {
            validate_similar_to_expr(bin_expr, acc);
        }
        _ => (),
    }
}

fn validate_escape_expr(bin_expr: &ast::BinExpr, escape: &SyntaxToken, acc: &mut Vec<SyntaxError>) {
    let parent = bin_expr.syntax().parent().and_then(ast::BinExpr::cast);
    let is_rhs = parent
        .as_ref()
        .and_then(|parent| parent.rhs())
        .is_some_and(|rhs| rhs.syntax() == bin_expr.syntax());
    let follows_pattern_match = match parent {
        Some(parent) if is_rhs => matches!(
            parent.op(),
            Some(
                ast::BinOp::Like(_)
                    | ast::BinOp::Ilike(_)
                    | ast::BinOp::NotLike(_)
                    | ast::BinOp::NotIlike(_)
                    | ast::BinOp::SimilarTo(_)
                    | ast::BinOp::NotSimilarTo(_)
            )
        ),
        _ => false,
    };
    if !follows_pattern_match {
        acc.push(SyntaxError::new(
            "`escape` must follow `like`, `ilike`, or `similar to`",
            escape.text_range(),
        ));
    }
}

fn validate_similar_to_expr(bin_expr: &ast::BinExpr, acc: &mut Vec<SyntaxError>) {
    let Some(ast::Expr::CallExpr(call)) = bin_expr.rhs() else {
        return;
    };
    let token = call
        .any_fn()
        .and_then(|it| it.any_token())
        .or_else(|| call.some_fn().and_then(|it| it.some_token()))
        .or_else(|| call.all_fn().and_then(|it| it.all_token()));
    if let Some(token) = token {
        acc.push(SyntaxError::new(
            format!("`similar to` cannot be used with `{}`", token.text()),
            token.text_range(),
        ));
    }
}

// see: https://christopher.xyz/2020/08/01/any-all-pg.html
fn validate_in_expr(bin_expr: &ast::BinExpr, acc: &mut Vec<SyntaxError>) {
    let rhs = match bin_expr.rhs() {
        None | Some(ast::Expr::ParenExpr(_)) => return,
        Some(ast::Expr::TupleExpr(tuple)) if tuple.row_token().is_none() => {
            if tuple.exprs().next().is_none() {
                acc.push(SyntaxError::new(
                    "expected at least one expression in `in` list",
                    tuple.syntax().text_range(),
                ));
            }
            return;
        }
        Some(rhs) => rhs,
    };
    acc.push(SyntaxError::new(
        "expected parenthesized value list or subquery",
        rhs.syntax().text_range(),
    ));
}

fn validate_overlaps_expr(bin_expr: &ast::BinExpr, acc: &mut Vec<SyntaxError>) {
    for operand in [bin_expr.lhs(), bin_expr.rhs()].into_iter().flatten() {
        match operand {
            ast::Expr::TupleExpr(tuple) if tuple.exprs().count() != 2 => {
                acc.push(SyntaxError::new(
                    format!(
                        "expected 2 values in `overlaps` operand, found {}",
                        tuple.exprs().count()
                    ),
                    tuple.syntax().text_range(),
                ));
            }
            ast::Expr::TupleExpr(_) => (),
            operand => acc.push(SyntaxError::new(
                "`overlaps` operand must be a row expression",
                operand.syntax().text_range(),
            )),
        }
    }
}

fn validate_join_expr(join_expr: &ast::JoinExpr, acc: &mut Vec<SyntaxError>) {
    let Some(join) = join_expr.join() else {
        return;
    };

    let Some(join_type) = join.join_type() else {
        return;
    };

    enum JoinClause {
        Required,
        NotAllowed,
    }
    use JoinClause::*;

    let join_clause = if join.natural_token().is_some() {
        NotAllowed
    } else {
        match join_type {
            ast::JoinType::JoinCross(_) => NotAllowed,
            ast::JoinType::JoinFull(_)
            | ast::JoinType::JoinInner(_)
            | ast::JoinType::JoinLeft(_)
            | ast::JoinType::JoinRight(_) => Required,
        }
    };

    let join_name = if join.natural_token().is_some() {
        "natural"
    } else {
        match join_type {
            ast::JoinType::JoinCross(_) => "cross",
            ast::JoinType::JoinFull(_) => "full",
            ast::JoinType::JoinInner(_) => "inner",
            ast::JoinType::JoinLeft(_) => "left",
            ast::JoinType::JoinRight(_) => "right",
        }
    };

    match join_clause {
        Required => {
            if join.join_condition().is_none() {
                let end = join_expr.syntax().text_range().end();
                acc.push(SyntaxError::new(
                    format!("`{join_name}` join requires an `on` or `using` clause"),
                    TextRange::new(end, end),
                ));
            }
        }
        NotAllowed => {
            if let Some(ast::JoinCondition::JoinUsingClause(using_clause)) = join.join_condition() {
                acc.push(SyntaxError::new(
                    format!("`{join_name}` joins cannot have a `using` clause"),
                    using_clause.syntax().text_range(),
                ));
            }
        }
    }
}

fn validate_json_array_fn(it: &ast::JsonArrayFn, acc: &mut Vec<SyntaxError>) {
    let Some(select) = it.json_select_formats().next() else {
        return;
    };
    if it.json_expr_formats().next().is_none() {
        return;
    }
    acc.push(SyntaxError::new(
        "subquery must be the only argument",
        select.syntax().text_range(),
    ));
}

fn validate_json_object_fn(it: &ast::JsonObjectFn, acc: &mut Vec<SyntaxError>) {
    let Some(key_value) = it.json_key_values().next() else {
        return;
    };
    let Some(func_arg) = it.func_arg_exprs().next() else {
        return;
    };
    let key_value = key_value.syntax().text_range();
    let func_arg = func_arg.syntax().text_range();
    let range = std::cmp::max_by_key(func_arg, key_value, |range| range.start());
    acc.push(SyntaxError::new(
        "cannot mix `key: value` pairs with other arguments",
        range,
    ));
}

fn validate_array_expr(array_expr: &ast::ArrayExpr, acc: &mut Vec<SyntaxError>) {
    if array_expr.array_token().is_none() {
        let parent_kind = array_expr.syntax().parent().map(|x| x.kind());
        if matches!(parent_kind, Some(ARRAY_EXPR)) {
            return;
        }
        let expr_range = array_expr.syntax().text_range();
        let range = TextRange::new(expr_range.start(), expr_range.start());
        acc.push(SyntaxError::new(
            "array literal requires the `array` keyword",
            range,
        ));
    }
    if array_expr.l_paren_token().is_some() && !array_has_select_variant(array_expr) {
        let range = match array_expr.exprs().next() {
            Some(expr) => expr.syntax().text_range(),
            None => array_expr.syntax().text_range(),
        };
        acc.push(SyntaxError::new("expected subquery", range));
    }
}

fn array_has_select_variant(array_expr: &ast::ArrayExpr) -> bool {
    array_expr.select_variant().is_some()
        || array_expr.exprs().any(
            |expr| matches!(expr, ast::Expr::ParenExpr(paren) if paren_has_select_variant(&paren)),
        )
}

fn paren_has_select_variant(paren_expr: &ast::ParenExpr) -> bool {
    paren_expr.select_variant().is_some()
        || matches!(paren_expr.expr(), Some(ast::Expr::ParenExpr(paren)) if paren_has_select_variant(&paren))
}

fn validate_prefix_expr(prefix_expr: &ast::PrefixExpr, acc: &mut Vec<SyntaxError>) {
    let Some(ast::PrefixOp::CustomOp(op)) = prefix_expr.op() else {
        return;
    };
    let text = op.syntax().text();
    if ["<=", ">=", "<>", "!=", "=>"].iter().any(|it| text == *it) {
        acc.push(SyntaxError::new(
            format!("`{text}` cannot be used as a prefix operator"),
            op.syntax().text_range(),
        ));
        return;
    }
    validate_custom_op(&op, acc);
}

// NAMEDATALEN == 64 and idents and operators can be NAMEDATALEN - 1
const MAX_OPERATOR_LEN: TextSize = TextSize::new(63);
fn validate_custom_op_length(op: &ast::CustomOp, acc: &mut Vec<SyntaxError>) {
    let range = op.syntax().text_range();
    if range.len() > MAX_OPERATOR_LEN {
        acc.push(SyntaxError::new(
            "operator name cannot be longer than 63 characters",
            range,
        ));
    }
}

// https://www.postgresql.org/docs/17/sql-createoperator.html
fn validate_custom_op(op: &ast::CustomOp, acc: &mut Vec<SyntaxError>) {
    // TODO: there's more we can validate
    let mut found = 0;
    for node_or_token in op.syntax().children_with_tokens() {
        match node_or_token {
            squawk_rowan::NodeOrToken::Node(_) => (),
            squawk_rowan::NodeOrToken::Token(_) => {
                found += 1;
            }
        }
        if found >= 2 {
            return;
        }
    }
    let token = op.syntax().children_with_tokens().find_map(|x| match x {
        squawk_rowan::NodeOrToken::Node(_) => None,
        squawk_rowan::NodeOrToken::Token(tk) => Some(tk.kind()),
    });
    if let Some(STAR | SLASH | L_ANGLE | R_ANGLE | EQ | PERCENT | CARET) = token {
        acc.push(SyntaxError::new(
            "invalid operator",
            op.syntax().text_range(),
        ));
    }
}

fn validate_create_function(function: &ast::CreateFunction, acc: &mut Vec<SyntaxError>) {
    validate_routine_body(function.option_list(), function.body(), acc);
    validate_variadic_params(function.param_list(), ParamContext::Func, acc);

    let returns_table = function
        .ret_type()
        .is_some_and(|ret_type| ret_type.table_token().is_some());
    if !returns_table {
        return;
    }

    let Some(params) = function.param_list() else {
        return;
    };
    for param in params.all_params() {
        let invalid_mode = match param.mode() {
            Some(ast::ParamMode::ParamOut(mode)) => Some(mode.syntax().text_range()),
            Some(ast::ParamMode::ParamInOut(mode)) => Some(mode.syntax().text_range()),
            Some(ast::ParamMode::ParamIn(_) | ast::ParamMode::ParamVariadic(_)) | None => None,
        };
        if let Some(range) = invalid_mode {
            acc.push(SyntaxError::new(
                "`out` and `inout` parameters are not allowed in `table` functions",
                range,
            ));
        }
    }
}

fn validate_create_procedure(procedure: &ast::CreateProcedure, acc: &mut Vec<SyntaxError>) {
    validate_routine_body(procedure.option_list(), procedure.body(), acc);
    validate_variadic_params(procedure.param_list(), ParamContext::Procedure, acc);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ParamContext {
    Func,
    Agg,
    Procedure,
}

fn validate_variadic_params(
    params: Option<ast::ParamList>,
    context: ParamContext,
    acc: &mut Vec<SyntaxError>,
) {
    let Some(params) = params else {
        return;
    };
    validate_variadic_param_iter(params.all_params(), context, acc);
}

fn validate_aggregate_variadic_params(params: Option<ast::ParamList>, acc: &mut Vec<SyntaxError>) {
    let Some(params) = params else {
        return;
    };
    validate_variadic_param_iter(params.params(), ParamContext::Agg, acc);
    if let Some(order_by) = params.aggregate_order_by() {
        validate_variadic_param_iter(order_by.params(), ParamContext::Agg, acc);
    }
}

fn validate_variadic_param_iter(
    params: impl Iterator<Item = ast::Param>,
    context: ParamContext,
    acc: &mut Vec<SyntaxError>,
) {
    let mut seen_variadic = false;
    for param in params {
        if !seen_variadic {
            seen_variadic = matches!(param.mode(), Some(ast::ParamMode::ParamVariadic(_)));
            continue;
        }
        if matches!(param.mode(), Some(ast::ParamMode::ParamOut(_))) {
            if matches!(context, ParamContext::Func | ParamContext::Agg) {
                continue;
            }
            acc.push(SyntaxError::new(
                "`variadic` parameter must be the last parameter",
                param.syntax().text_range(),
            ));
            continue;
        }
        acc.push(SyntaxError::new(
            "`variadic` parameter must be the last input parameter",
            param.syntax().text_range(),
        ));
    }
}

fn validate_param_defaults(params: Option<ast::ParamList>, acc: &mut Vec<SyntaxError>) {
    let Some(params) = params else {
        return;
    };
    for param in params.all_params() {
        if let Some(default) = param.param_default() {
            acc.push(SyntaxError::new(
                "parameter defaults are not allowed",
                default.syntax().text_range(),
            ));
        }
    }
}

fn validate_aggregate_params(aggregate_params: Option<ast::ParamList>, acc: &mut Vec<SyntaxError>) {
    validate_param_defaults(aggregate_params.clone(), acc);
    if let Some(params) = aggregate_params {
        for p in params.all_params() {
            if let Some(mode) = p.mode() {
                match mode {
                    ast::ParamMode::ParamOut(param_out) => acc.push(SyntaxError::new(
                        "`out` parameters are not allowed in aggregates",
                        param_out.syntax().text_range(),
                    )),
                    ast::ParamMode::ParamInOut(param_in_out) => acc.push(SyntaxError::new(
                        "`inout` parameters are not allowed in aggregates",
                        param_in_out.syntax().text_range(),
                    )),
                    ast::ParamMode::ParamIn(_) | ast::ParamMode::ParamVariadic(_) => (),
                }
            }
        }
    }
}

fn validate_non_standard_param(param: &ast::NonStandardParam, acc: &mut Vec<SyntaxError>) {
    acc.push(
        SyntaxError::new("invalid parameter type", param.syntax().text_range())
            .with_help("use positional parameters like `$1` instead"),
    );
}

fn plural_supplied(count: usize) -> &'static str {
    if count == 1 {
        "argument was"
    } else {
        "arguments were"
    }
}

const CONFLICTING_OPTIONS: &str = "conflicting or redundant options";

#[derive(Clone, Copy, PartialEq)]
enum FuncOptionGroup {
    As,
    Cost,
    Language,
    Leakproof,
    Parallel,
    Rows,
    Security,
    Strict,
    Support,
    Transform,
    Volatility,
    Window,
}

fn func_option_group(option: &ast::FuncOption) -> Option<FuncOptionGroup> {
    let group = match option {
        ast::FuncOption::AsFuncOption(_) => FuncOptionGroup::As,
        ast::FuncOption::CostFuncOption(_) => FuncOptionGroup::Cost,
        ast::FuncOption::LanguageFuncOption(_) => FuncOptionGroup::Language,
        ast::FuncOption::LeakproofFuncOption(_) | ast::FuncOption::NotLeakproofFuncOption(_) => {
            FuncOptionGroup::Leakproof
        }
        ast::FuncOption::ParallelFuncOption(_) => FuncOptionGroup::Parallel,
        ast::FuncOption::RowsFuncOption(_) => FuncOptionGroup::Rows,
        ast::FuncOption::SecurityDefinerFuncOption(_)
        | ast::FuncOption::SecurityInvokerFuncOption(_) => FuncOptionGroup::Security,
        ast::FuncOption::CalledOnNullInputFuncOption(_)
        | ast::FuncOption::ReturnsNullOnNullInputFuncOption(_)
        | ast::FuncOption::StrictFuncOption(_) => FuncOptionGroup::Strict,
        ast::FuncOption::SupportFuncOption(_) => FuncOptionGroup::Support,
        ast::FuncOption::TransformFuncOption(_) => FuncOptionGroup::Transform,
        ast::FuncOption::VolatilityFuncOption(_) => FuncOptionGroup::Volatility,
        ast::FuncOption::WindowFuncOption(_) => FuncOptionGroup::Window,
        ast::FuncOption::ResetFuncOption(_) | ast::FuncOption::SetFuncOption(_) => return None,
    };
    Some(group)
}

fn validate_func_option_list(option_list: &ast::FuncOptionList, acc: &mut Vec<SyntaxError>) {
    let mut seen: Vec<FuncOptionGroup> = vec![];
    for option in option_list.options() {
        let Some(group) = func_option_group(&option) else {
            continue;
        };
        if seen.contains(&group) {
            acc.push(SyntaxError::new(
                CONFLICTING_OPTIONS,
                option.syntax().text_range(),
            ));
        } else {
            seen.push(group);
        }
    }
}

fn validate_routine_body(
    option_list: Option<ast::FuncOptionList>,
    body: Option<ast::RoutineBody>,
    acc: &mut Vec<SyntaxError>,
) {
    let Some(body) = body else {
        return;
    };
    let has_as_option = option_list
        .into_iter()
        .flat_map(|options| options.options())
        .any(|option| matches!(option, ast::FuncOption::AsFuncOption(_)));
    if has_as_option {
        acc.push(SyntaxError::new(
            "function body specified more than once",
            body.syntax().text_range(),
        ));
    }
}

fn validate_do(do_: &ast::Do, acc: &mut Vec<SyntaxError>) {
    let mut seen_language = false;
    let mut seen_body = false;
    for part in do_.language_and_body() {
        let (seen, range) = match part {
            Either::Left(language) => {
                if let Some(language_name) = language.language_name()
                    && language_name.name == SqlBody::LANGUAGE
                {
                    acc.push(SyntaxError::new(
                        "`do` does not support `language sql`",
                        language_name.range,
                    ));
                }
                (&mut seen_language, language.syntax().text_range())
            }
            Either::Right(body) => (&mut seen_body, body.syntax().text_range()),
        };
        if *seen {
            acc.push(SyntaxError::new(CONFLICTING_OPTIONS, range));
        } else {
            *seen = true;
        }
    }
}
