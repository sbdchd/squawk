use squawk_ide_db::{Db, semantic_index};
use squawk_sema::file::FileId;
use squawk_syntax::SyntaxNode;
use squawk_syntax::ast::{self, AstNode};
use squawk_syntax::column_name::ColumnName;

pub(crate) fn target_column_name(
    db: &dyn Db,
    file_id: FileId,
    target: &ast::Target,
    column: &ColumnName,
    node: &SyntaxNode,
) -> Option<String> {
    match column {
        ColumnName::Star => {
            let select = node.ancestors().find_map(ast::SelectVariant::cast)?;
            if !target
                .syntax()
                .text_range()
                .contains_range(select.syntax().text_range())
            {
                return None;
            }
            let index = semantic_index(db, file_id);
            let name = index.query_column_name(file_id, &select)?;
            Some(index.names.resolve(name).to_owned())
        }
        ColumnName::Column(_) | ColumnName::UnknownColumn(_) => column.to_string(),
    }
}
