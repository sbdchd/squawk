use smallvec::{SmallVec, smallvec};
use squawk_rowan::{TextRange, TextSize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedText {
    text: String,
    marks: SmallVec<[Mark; 1]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Mark {
    decoded: u32,
    pos: u32,
}

impl DecodedText {
    pub fn new(pos: TextSize) -> Self {
        Self {
            text: String::new(),
            marks: smallvec![Mark {
                decoded: 0,
                pos: pos.into(),
            }],
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn into_text(self) -> String {
        self.text
    }

    pub fn push_str(&mut self, text: &str, pos: TextSize) {
        self.sync(pos);
        self.text.push_str(text);
    }

    pub fn push_char(&mut self, c: char, pos: TextSize) {
        self.sync(pos);
        self.text.push(c);
    }

    pub fn mark_end(&mut self, pos: TextSize) {
        self.sync(pos);
    }

    fn sync(&mut self, pos: TextSize) {
        let decoded = u32::try_from(self.text.len()).unwrap();
        let pos = pos.into();
        match self.marks.last_mut() {
            Some(mark) if mark.decoded == decoded => mark.pos = pos,
            Some(mark) if mark.pos + (decoded - mark.decoded) == pos => (),
            _ => self.marks.push(Mark { decoded, pos }),
        }
    }

    pub fn source_pos(&self, offset: TextSize) -> TextSize {
        let offset = u32::from(offset);
        let idx = self.marks.partition_point(|mark| mark.decoded <= offset);
        let mark = &self.marks[idx.saturating_sub(1)];
        TextSize::new(mark.pos + offset.saturating_sub(mark.decoded))
    }

    pub fn source_range(&self, range: TextRange) -> TextRange {
        TextRange::new(self.source_pos(range.start()), self.source_pos(range.end()))
    }

    pub fn decoded_pos(&self, position: TextSize) -> Option<TextSize> {
        let position = u32::from(position);
        let decoded_end = u32::try_from(self.text.len()).unwrap();
        let source_start = self.marks.first()?.pos;
        let source_end = u32::from(self.source_pos(TextSize::new(decoded_end)));
        if !(source_start..=source_end).contains(&position) {
            return None;
        }

        let idx = self.marks.partition_point(|mark| mark.pos <= position);
        let mark = &self.marks[idx - 1];
        let decoded = mark.decoded + position - mark.pos;
        let decoded = self
            .marks
            .get(idx)
            .map_or(decoded, |next| decoded.min(next.decoded - 1));
        let decoded = self
            .text
            .floor_char_boundary(usize::try_from(decoded).unwrap());
        Some(TextSize::new(u32::try_from(decoded).unwrap()))
    }
}

#[cfg(test)]
mod tests {
    use insta::assert_snapshot;
    use squawk_rowan::TextSize;

    use crate::{
        SourceFile,
        ast::{self, AstNode},
    };

    fn decoded_cursor(sql: &str) -> String {
        const MARKER: &str = "$0";
        let cursor = sql.find(MARKER).expect("no $0 marker");
        let sql = sql.replacen(MARKER, "", 1);

        let parse = SourceFile::parse(&sql);
        assert_eq!(parse.errors(), []);
        let decoded = parse
            .tree()
            .syntax()
            .descendants()
            .find_map(ast::Literal::cast)
            .and_then(|literal| literal.decoded_value())
            .expect("no string literal");

        let cursor = decoded
            .decoded_pos(TextSize::try_from(cursor).unwrap())
            .expect("cursor is outside the literal");
        let mut text = decoded.into_text();
        text.insert_str(usize::from(cursor), MARKER);
        text
    }

    #[test]
    fn decoded_pos_between_continued_strings_after_multibyte_char() {
        assert_snapshot!(decoded_cursor("select 'select é$0'\n'a';"), @"select $0éa");
        assert_snapshot!(decoded_cursor("select 'select é'\n$0'a';"), @"select $0éa");
        assert_snapshot!(decoded_cursor("select 'select é'\n'$0a';"), @"select é$0a");
    }

    #[test]
    fn decoded_pos_inside_escape_for_multibyte_char() {
        assert_snapshot!(decoded_cursor(r"select e'begin \$0u00e9; end;';"), @"begin $0é; end;");
        assert_snapshot!(decoded_cursor(r"select e'begin \u00e$09; end;';"), @"begin $0é; end;");
        assert_snapshot!(decoded_cursor(r"select e'begin \u00e9$0; end;';"), @"begin é$0; end;");
    }
}
