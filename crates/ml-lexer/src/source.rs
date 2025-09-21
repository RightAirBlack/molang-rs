use std::iter::Peekable;

pub trait SourceRead {
    fn consume_cur_char(&mut self) -> char;
    fn peek_cur_char(&mut self) -> char;
    fn peek_next_char(&mut self) -> char;
    fn is_eof(&mut self) -> bool;
}

pub struct SourceReaderForStr<'s> {
    source: Peekable<std::str::Chars<'s>>,
}

impl<'s> SourceReaderForStr<'s> {
    pub fn new(s: &'s str) -> Self {
        let source = s.chars().peekable();
        Self { source }
    }
}

impl<'s> SourceRead for SourceReaderForStr<'s> {
    fn consume_cur_char(&mut self) -> char {
        self.source.next().unwrap_or_default()
    }

    fn peek_cur_char(&mut self) -> char {
        self.source.peek().copied().unwrap_or_default()
    }

    fn peek_next_char(&mut self) -> char {
        let mut s = self.source.clone();
        s.next();
        s.peek().copied().unwrap_or_default()
    }

    fn is_eof(&mut self) -> bool {
        self.source.peek().is_none()
    }
}
