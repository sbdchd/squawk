use squawk_rowan::{TextRange, TextSize};
use squawk_sema::file::{FilePosition, FileRange, InFile};
use squawk_sema::ir::Item;
use squawk_sema::semantic_index::{AsOf, SemanticIndex};
use squawk_syntax::ast;

use crate::goto_definition::item_definitions;
use squawk_ide_db::offsets::item_at_position;
use squawk_ide_db::{Db, parse, semantic_index};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Declarations {
    Include,
    Exclude,
}

pub fn find_references(
    db: &dyn Db,
    position: InFile<TextSize>,
    declarations: Declarations,
) -> Vec<InFile<TextRange>> {
    let file = position.file_id;
    find_references_with_index(
        semantic_index(db, file),
        &parse(db, file).tree(),
        position,
        declarations,
    )
}

pub(crate) fn find_references_with_index(
    index: &SemanticIndex,
    file: &ast::SourceFile,
    position: FilePosition,
    declarations: Declarations,
) -> Vec<FileRange> {
    let Some(item) = item_at_position(index, file, position) else {
        return vec![];
    };
    let mut definitions = item_definitions(index, item.value.item, AsOf::Latest);
    if definitions.is_empty() {
        return vec![];
    }
    let range = item.map(|item| item.range);
    if !definitions.contains(&range) {
        definitions.push(range);
    }
    let mut references: Vec<FileRange> = match declarations {
        Declarations::Include => definitions.to_vec(),
        Declarations::Exclude => vec![],
    };
    for item in index.items() {
        if !matches!(item.value.item, Item::Reference(_)) {
            continue;
        }
        if item_definitions(index, item.value.item, AsOf::Latest)
            .iter()
            .any(|definition| definitions.contains(definition))
        {
            references.push(item.map(|item| item.range));
        }
    }
    references.sort_unstable_by_key(|range| {
        (
            range.file_id != position.file_id,
            range.file_id,
            range.value.start(),
            range.value.end(),
        )
    });
    references.dedup();
    references.shrink_to_fit();
    references
}

#[cfg(test)]
mod tests;
