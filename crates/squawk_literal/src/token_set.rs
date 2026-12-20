use crate::token::TokenKind;

#[derive(Clone, Copy)]
pub(crate) struct TokenSet(u32);

impl TokenSet {
    pub(crate) const fn new(kinds: &[TokenKind]) -> TokenSet {
        let mut res = 0;
        let mut i = 0;
        while i < kinds.len() {
            res |= 1 << kinds[i] as u32;
            i += 1;
        }
        TokenSet(res)
    }

    pub(crate) const fn union(self, other: TokenSet) -> TokenSet {
        TokenSet(self.0 | other.0)
    }

    pub(crate) const fn contains(self, kind: TokenKind) -> bool {
        self.0 & (1 << kind as u32) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::TokenSet;
    use crate::token::TokenKind::*;

    #[test]
    fn token_set_works_for_tokens() {
        let ts = TokenSet::new(&[EOF, COMMA]).union(TokenSet::new(&[TEXT]));
        assert!(ts.contains(EOF));
        assert!(ts.contains(COMMA));
        assert!(ts.contains(TEXT));
        assert!(!ts.contains(WHITESPACE));
    }
}
