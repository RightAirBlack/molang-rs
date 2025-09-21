use ml_utils::{Position, Span, Sym, SymPool};
use std::{char, fmt::Display};
use strum_macros::EnumString;

use crate::source::SourceRead;

pub mod source;

#[derive(Clone, Copy)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new<T>(kind: T, from: Position, to: Position) -> Self
    where
        T: Into<TokenKind>,
    {
        let span = Span::new(from, to);
        Self {
            kind: kind.into(),
            span,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum TokenKind {
    EOF,
    HeadIdent(Sym, Sym),
    Ident(Sym),
    NumericInt(i64),
    Numeric(f64),
    String(Sym),
    Bool(bool),
    Punctuator(Punctuator),
    Keyword(Keyword),
}

macro_rules! impl_into_tokenkind {
    ($($type_name:ty => $variant_name:ident);*$(;)*) => {
        $(
            impl From<$type_name> for TokenKind {
                fn from(value: $type_name) -> Self {
                    TokenKind::$variant_name(value)
                }
            })*
    };
}
impl_into_tokenkind! {
    i64 => NumericInt ;
    f64 => Numeric;
    bool => Bool;
    Punctuator => Punctuator;
    Keyword => Keyword
}
#[derive(Clone, Copy, EnumString, Debug)]
pub enum Punctuator {
    #[strum(serialize = "+")]
    Add,
    #[strum(serialize = "-")]
    Sub,
    #[strum(serialize = "*")]
    Star,
    #[strum(serialize = "/")]
    Div,
    #[strum(serialize = "%")]
    Mod,
    #[strum(serialize = "(")]
    OpenParen,
    #[strum(serialize = "[")]
    OpenBlock,
    #[strum(serialize = "{")]
    OpenBracket,
    #[strum(serialize = ")")]
    CloseParen,
    #[strum(serialize = "]")]
    CloseBlock,
    #[strum(serialize = "}")]
    CloseBracket,

    #[strum(serialize = "&")]
    And,
    #[strum(serialize = "|")]
    Or,
    #[strum(serialize = "!")]
    Not,
    #[strum(serialize = "~")]
    Xor,
    #[strum(serialize = "^")]
    Neg,
    #[strum(serialize = "&&")]
    LogicAnd,
    #[strum(serialize = "||")]
    LogicOr,

    #[strum(serialize = ".")]
    Dot,
    #[strum(serialize = "?.")]
    Optional,
    #[strum(serialize = "=")]
    Assign,
    #[strum(serialize = "?")]
    Question,
    #[strum(serialize = ",")]
    Comma,
    #[strum(serialize = ":")]
    Colon,
    #[strum(serialize = ";")]
    Semicolon,
    #[strum(serialize = "==")]
    Eq,
    #[strum(serialize = "!=")]
    NotEq,
    #[strum(serialize = ">")]
    GreaterThan,
    #[strum(serialize = ">=")]
    GreaterThanOrEq,
    #[strum(serialize = "<")]
    LessThan,
    #[strum(serialize = "<=")]
    LessThanOrEq,
}

#[derive(Clone, Copy, EnumString, Debug)]
pub enum Keyword {
    #[strum(serialize = "if")]
    If,
    #[strum(serialize = "for")]
    For,
    #[strum(serialize = "return")]
    Return,
}

#[derive(thiserror::Error, Debug)]
pub enum TokenErrorKind {
    #[error("Invalid character `{:#x}`",*.0 as u32)]
    InvalidCharacter(char),
    #[error("Invalid token")]
    InvalidToken,
    #[error("Invalid numeric token")]
    InvalidNumber,
    #[error("invalid escape sequence `\\{}`",*.0)]
    InvalidEscape(char),
    #[error("Unknown Error `{0}`")]
    Internal(#[from] anyhow::Error),
    #[error("Block comment not closed")]
    BlockComentNotClosed,
}
#[derive(Debug, thiserror::Error)]
pub struct TokenError {
    kind: TokenErrorKind,
    span: Span,
}

impl TokenError {
    pub fn new(kind: TokenErrorKind, from: Position, to: Position) -> Self {
        let span = Span::new(from, to);
        Self { kind, span }
    }
    pub fn new_witn_span(kind: TokenErrorKind, span: Span) -> Self {
        Self { kind, span }
    }
}

impl Display for TokenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "TokenError:{}[{:?}|{:?}] ",
            self.kind, self.span.from, self.span.to
        )
    }
}
pub struct Lexer {
    start_pos: Position,
    cur_pos: Position,
    ascii_buffer: Vec<u8>,
    string_buffer: String,
}
impl Lexer {
    pub fn new(start_pos: Position, cur_pos: Position) -> Self {
        let ascii_buffer = vec![];
        let string_buffer = String::new();
        Self {
            start_pos,
            cur_pos,
            ascii_buffer,
            string_buffer,
        }
    }

    fn inc_row(&mut self) -> &mut Self {
        self.cur_pos.clear_column().inc_row();
        self
    }

    fn inc_column(&mut self) -> &mut Self {
        self.cur_pos.inc_column();
        self
    }

    pub fn get_next_token<S>(
        &mut self,
        source_reader: &mut S,
        sym_pool: &mut SymPool,
    ) -> std::result::Result<Token, TokenError>
    where
        S: SourceRead,
    {
        loop {
            self.start_pos = self.cur_pos;
            let ch = source_reader.consume_cur_char();
            if ch == '\x00' {
                return Ok(Token::new(TokenKind::EOF, self.start_pos, self.start_pos));
            }
            if try_consume_line_terminator(source_reader, ch) {
                self.inc_row();
            }
            self.inc_column();
            if is_whitespace(ch) {
                continue;
            }

            match ch {
                // start process the Punctuator
                '+' => {
                    return Ok(Token::new(Punctuator::Add, self.start_pos, self.cur_pos));
                }
                '-' => {
                    match source_reader.peek_cur_char() {
                        // '0'..='9' => {
                        //     return self.parse_numeric_literal(start_pos,self.cur_pos, cur_char);
                        // }
                        _ => {}
                    }

                    return Ok(Token::new(Punctuator::Sub, self.start_pos, self.cur_pos));
                }
                '*' => {
                    return Ok(Token::new(Punctuator::Star, self.start_pos, self.cur_pos));
                }
                '/' => match source_reader.peek_cur_char() {
                    '*' => {
                        self.inc_column();
                        source_reader.consume_cur_char();
                        self.skip_block_comment(source_reader)?;
                        continue;
                    }
                    '/' => {
                        self.inc_column();
                        source_reader.consume_cur_char();
                        self.skip_line_comment(source_reader)?;
                        continue;
                    }

                    _ => {
                        return Ok(Token::new(Punctuator::Div, self.start_pos, self.cur_pos));
                    }
                },
                '%' => {
                    return Ok(Token::new(Punctuator::Mod, self.start_pos, self.cur_pos));
                }
                '&' => {
                    match source_reader.peek_cur_char() {
                        '&' => {
                            self.inc_column();
                            source_reader.consume_cur_char();

                            return Ok(Token::new(
                                Punctuator::LogicAnd,
                                self.start_pos,
                                self.cur_pos,
                            ));
                        }

                        _ => {}
                    }
                    return Ok(Token::new(Punctuator::And, self.start_pos, self.cur_pos));
                }
                '|' => match source_reader.peek_cur_char() {
                    '|' => {
                        self.inc_column();
                        source_reader.consume_cur_char();

                        return Ok(Token::new(
                            Punctuator::LogicOr,
                            self.start_pos,
                            self.cur_pos,
                        ));
                    }

                    _ => {
                        return Ok(Token::new(Punctuator::Or, self.start_pos, self.cur_pos));
                    }
                },
                '=' => match source_reader.peek_cur_char() {
                    '=' => {
                        self.inc_column();
                        source_reader.consume_cur_char();

                        return Ok(Token::new(Punctuator::Eq, self.start_pos, self.cur_pos));
                    }

                    _ => {
                        return Ok(Token::new(Punctuator::Assign, self.start_pos, self.cur_pos));
                    }
                },
                '?' => match source_reader.peek_cur_char() {
                    '.' => {
                        self.inc_column();
                        source_reader.consume_cur_char();
                        return Ok(Token::new(
                            Punctuator::Optional,
                            self.start_pos,
                            self.cur_pos,
                        ));
                    }

                    _ => {
                        return Ok(Token::new(
                            Punctuator::Question,
                            self.start_pos,
                            self.cur_pos,
                        ));
                    }
                },
                '>' => match source_reader.peek_cur_char() {
                    '=' => {
                        self.inc_column();
                        source_reader.consume_cur_char();
                        return Ok(Token::new(
                            Punctuator::GreaterThanOrEq,
                            self.start_pos,
                            self.cur_pos,
                        ));
                    }

                    _ => {
                        return Ok(Token::new(
                            Punctuator::GreaterThan,
                            self.start_pos,
                            self.cur_pos,
                        ));
                    }
                },
                '<' => match source_reader.peek_cur_char() {
                    '=' => {
                        self.inc_column();
                        source_reader.consume_cur_char();
                        return Ok(Token::new(
                            Punctuator::LessThanOrEq,
                            self.start_pos,
                            self.cur_pos,
                        ));
                    }

                    _ => {
                        return Ok(Token::new(
                            Punctuator::LessThan,
                            self.start_pos,
                            self.cur_pos,
                        ));
                    }
                },
                '^' => {
                    return Ok(Token::new(Punctuator::Xor, self.start_pos, self.cur_pos));
                }
                '!' => {
                    if self.advance_expected_char(source_reader, '=') {
                        return Ok(Token::new(Punctuator::NotEq, self.start_pos, self.cur_pos));
                    }

                    return Ok(Token::new(Punctuator::Not, self.start_pos, self.cur_pos));
                }
                '.' => {
                    return Ok(Token::new(Punctuator::Dot, self.start_pos, self.cur_pos));
                }
                '(' => {
                    return Ok(Token::new(
                        Punctuator::OpenParen,
                        self.start_pos,
                        self.cur_pos,
                    ));
                }
                '[' => {
                    return Ok(Token::new(
                        Punctuator::OpenBracket,
                        self.start_pos,
                        self.cur_pos,
                    ));
                }
                '{' => {
                    return Ok(Token::new(
                        Punctuator::OpenBlock,
                        self.start_pos,
                        self.cur_pos,
                    ));
                }
                ')' => {
                    return Ok(Token::new(
                        Punctuator::CloseParen,
                        self.start_pos,
                        self.cur_pos,
                    ));
                }
                ']' => {
                    return Ok(Token::new(
                        Punctuator::CloseBracket,
                        self.start_pos,
                        self.cur_pos,
                    ));
                }
                '}' => {
                    return Ok(Token::new(
                        Punctuator::CloseBlock,
                        self.start_pos,
                        self.cur_pos,
                    ));
                }
                ':' => {
                    return Ok(Token::new(Punctuator::Colon, self.start_pos, self.cur_pos));
                }
                ';' => {
                    return Ok(Token::new(
                        Punctuator::Semicolon,
                        self.start_pos,
                        self.cur_pos,
                    ));
                }
                ',' => {
                    return Ok(Token::new(Punctuator::Comma, self.start_pos, self.cur_pos));
                }
                '~' => {
                    return Ok(Token::new(Punctuator::Neg, self.start_pos, self.cur_pos));
                }
                // end process the Punctuator
                // process the StringLiteral
                '"' | '\'' | '`' => {
                    return self.parse_string(source_reader, sym_pool, ch);
                }

                // process the  NumericLiteral
                '0'..='9' => {
                    return self.parse_numeric_literal(source_reader, ch);
                }

                // process the keyword or identifier
                _ => {
                    if !is_valid_ident(ch) {
                        return Err(TokenError::new(
                            TokenErrorKind::InvalidCharacter(ch),
                            self.start_pos,
                            self.cur_pos,
                        ));
                    }
                    return self.parse_ident(source_reader, sym_pool, ch);
                }
            }
        }
    }

    fn parse_string<S>(
        &mut self,
        source_reader: &mut S,
        sym_pool: &mut SymPool,
        expected: char,
    ) -> Result<Token, TokenError>
    where
        S: SourceRead,
    {
        self.string_buffer.clear();
        let mut ch = source_reader.peek_cur_char();
        while ch != expected {
            if ch == '\\' {
                let peek_char = source_reader.peek_next_char();
                match peek_char {
                    '\\' => {
                        self.string_buffer.push('\\');
                        source_reader.consume_cur_char();
                        source_reader.consume_cur_char();
                        self.inc_column().inc_column();
                    }
                    'n' => {
                        self.string_buffer.push('\n');
                        source_reader.consume_cur_char();
                        source_reader.consume_cur_char();
                        self.inc_column().inc_column();
                    }
                    't' => {
                        self.string_buffer.push('\t');
                        source_reader.consume_cur_char();
                        source_reader.consume_cur_char();
                        self.inc_column().inc_column();
                    }
                    'r' => {
                        self.string_buffer.push('\r');
                        source_reader.consume_cur_char();
                        source_reader.consume_cur_char();
                        self.inc_column().inc_column();
                    }
                    _ => {
                        return Err(TokenError::new(
                            TokenErrorKind::InvalidEscape(peek_char),
                            self.start_pos,
                            self.cur_pos,
                        ));
                    }
                }
            } else {
                self.string_buffer.push(ch);
                self.inc_column();
                source_reader.consume_cur_char();
            }
            ch = source_reader.peek_cur_char();
        }
        self.inc_column();
        source_reader.consume_cur_char();

        let sym = sym_pool.get_or_intern_string(self.string_buffer.as_str());
        Ok(Token::new(
            TokenKind::String(sym),
            self.start_pos,
            self.cur_pos,
        ))
    }

    fn parse_ident<S>(
        &mut self,
        source_reader: &mut S,
        sym_pool: &mut SymPool,
        ch: char,
    ) -> Result<Token, TokenError>
    where
        S: SourceRead,
    {
        self.ascii_buffer.clear();
        self.ascii_buffer.push(ch as _);

        let mut ch = source_reader.peek_cur_char();
        loop {
            if !is_valid_ident(ch) {
                break;
            }

            self.ascii_buffer.push(ch as _);
            source_reader.consume_cur_char();
            ch = source_reader.peek_cur_char();
            self.inc_column();
        }

        // UNWRAP SAFETY: the chars in `ascii_buffer` are always ASCII charaters!
        let ident = str::from_utf8(self.ascii_buffer.as_ref()).unwrap();

        if let Ok(keyword) = Keyword::try_from(ident) {
            return Ok(Token::new(
                TokenKind::Keyword(keyword),
                self.start_pos,
                self.cur_pos,
            ));
        }

        let sym = sym_pool.get_or_intern_ident(ident);
        return Ok(Token::new(
            TokenKind::Ident(sym),
            self.start_pos,
            self.cur_pos,
        ));
    }

    fn parse_numeric_literal<S>(
        &mut self,
        source_reader: &mut S,
        ch: char,
    ) -> Result<Token, TokenError>
    where
        S: SourceRead,
    {
        self.ascii_buffer.clear();

        if ch != '0' {
            self.ascii_buffer.push(ch as u8);
            return self.parse_numeric_literal_decimal(source_reader);
        }
        let peek_char = source_reader.peek_cur_char();
        match peek_char {
            'x' | 'X' => {
                self.inc_column();
                source_reader.consume_cur_char();
                return self.parse_numeric_literal_hexadecimal(source_reader);
            }
            '0'..='9' => {
                return self.parse_numeric_literal_decimal(source_reader);
            }
            _ => {
                return Ok(Token::new(
                    TokenKind::NumericInt(0),
                    self.start_pos,
                    self.cur_pos,
                ));
            }
        }
    }
    #[inline]
    fn parse_numeric_literal_hexadecimal<S>(
        &mut self,
        source_reader: &mut S,
    ) -> Result<Token, TokenError>
    where
        S: SourceRead,
    {
        loop {
            let ch = source_reader.peek_cur_char();
            if !is_hexadecimal_number(ch) {
                // if !is_whitespace(ch) {
                //     let err =
                //         TokenError::new(TokenErrorKind::InvalidToken, self.start_pos, self.cur_pos);
                //     return Err(err);
                // }
                break;
            }
            self.ascii_buffer.push(ch as u8);
            self.inc_column();
            source_reader.consume_cur_char();
        }

        let number = {
            // UNWRAP SAFETY: the chars in `ascii_buffer` are always ASCII charaters!
            let numeric_literal = str::from_utf8(self.ascii_buffer.as_ref()).unwrap();
            i64::from_str_radix(numeric_literal, 16)
        };
        match number {
            Ok(num) => {
                let token = Token::new(TokenKind::NumericInt(num), self.start_pos, self.cur_pos);

                return Ok(token);
            }
            Err(_) => {
                return Err(TokenError::new(
                    TokenErrorKind::InvalidNumber,
                    self.start_pos,
                    self.cur_pos,
                ));
            }
        }
    }

    #[inline]
    fn parse_numeric_literal_decimal<S>(
        &mut self,
        source_reader: &mut S,
    ) -> Result<Token, TokenError>
    where
        S: SourceRead,
    {
        let mut meet_dot = false;
        loop {
            let ch = source_reader.peek_cur_char();
            if is_decimal_number(ch) {
                self.ascii_buffer.push(ch as u8);
                self.inc_column();
                source_reader.consume_cur_char();
                continue;
            }
            match ch {
                '.' if !meet_dot => {
                    meet_dot = true;
                    self.ascii_buffer.push(ch as u8);
                    self.inc_column();
                    source_reader.consume_cur_char();
                }
                _ => {
                    if !is_valid_ident(ch) {
                        break;
                    }

                    return Err(TokenError::new(
                        TokenErrorKind::InvalidNumber,
                        self.start_pos,
                        self.cur_pos,
                    ));
                }
            }
        }
        // UNWRAP SAFETY: the chars in `ascii_buffer` are always ASCII charaters!
        let numeric_literal = str::from_utf8(self.ascii_buffer.as_ref()).unwrap();
        if meet_dot {
            let number = numeric_literal.parse::<f64>().map_err(|_| {
                TokenError::new(TokenErrorKind::InvalidNumber, self.start_pos, self.cur_pos)
            })?;
            return Ok(Token::new(
                TokenKind::Numeric(number),
                self.start_pos,
                self.cur_pos,
            ));
        } else {
            let number = numeric_literal.parse::<i64>();
            match number {
                Ok(number) => {
                    return Ok(Token::new(
                        TokenKind::NumericInt(number),
                        self.start_pos,
                        self.cur_pos,
                    ));
                }
                Err(_) => {
                    return Err(TokenError::new(
                        TokenErrorKind::InvalidNumber,
                        self.start_pos,
                        self.cur_pos,
                    ));
                }
            }
        }
    }
    fn advance_expected_char<S>(&mut self, source_reader: &mut S, expected: char) -> bool
    where
        S: SourceRead,
    {
        if source_reader.peek_cur_char() == expected {
            self.inc_column();
            source_reader.consume_cur_char();
            return true;
        }

        false
    }

    /// skip the block comment.
    ///
    /// For example,```/*kogasa*/tatara;```:
    ///
    ///     the current char should be `k` when enter the function
    ///
    ///     the current char should be `t` when exit the function
    fn skip_block_comment<S>(&mut self, source_reader: &mut S) -> Result<(), TokenError>
    where
        S: SourceRead,
    {
        // consume current char util `*/` matched
        loop {
            let ch = source_reader.consume_cur_char();
            if try_consume_line_terminator(source_reader, ch) {
                self.inc_row();
                continue;
            }

            self.inc_column();
            if ch == '*' && source_reader.peek_cur_char() == '/' {
                self.inc_column();
                source_reader.consume_cur_char();
                return Ok(());
            }
            if ch == '\u{0000}' || source_reader.is_eof() {
                let err = TokenError::new(
                    TokenErrorKind::BlockComentNotClosed,
                    self.start_pos,
                    self.cur_pos,
                );
                return Err(err);
            }
        }
    }
    /// skip the line comment.
    ///
    /// For example,
    ///
    ///  the current char should be `s` when enter the function
    ///
    ///  the current char should be `t` when exit the function
    ///
    ///
    /// >  tmp.koi=2//shi
    ///
    /// > tmp.koi='fumo'
    ///
    ///
    ///    
    fn skip_line_comment<S>(&mut self, source_reader: &mut S) -> Result<(), TokenError>
    where
        S: SourceRead,
    {
        // consume all the chars in this line.
        loop {
            let ch = source_reader.consume_cur_char();
            if try_consume_line_terminator(source_reader, ch) {
                self.inc_row();
                return Ok(());
            }

            self.inc_column();
        }
    }
}

/// return `true` if current char is line terminator.
fn try_consume_line_terminator<S>(source_reader: &mut S, ch: char) -> bool
where
    S: SourceRead,
{
    match ch {
        '\n' => true,
        '\r' => {
            if source_reader.peek_cur_char() == '\n' {
                source_reader.consume_cur_char();
            }
            true
        }
        '\u{2028}' | '\u{2029}' => true,
        _ => false,
    }
}
#[inline]
const fn is_decimal_number(ch: char) -> bool {
    ch.is_digit(10)
}
#[inline]
const fn is_hexadecimal_number(ch: char) -> bool {
    ch.is_digit(16)
}

#[inline]
const fn is_whitespace(ch: char) -> bool {
    ch.is_whitespace()
}
#[inline]
const fn is_valid_ident(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_'
}

#[cfg(test)]
mod tests {
    use ml_utils::{Position, SymPool};

    use crate::{Lexer, TokenKind, source::SourceReaderForStr};

    #[test]
    fn test_lexer() {
        let pos = Position::new(1, 1).unwrap();
        let mut lexer = Lexer::new(pos, pos);
        let source_reader =
            &mut SourceReaderForStr::new("1.0 21 ~ +_*/ id {[ 0x1f-i 'ghdfgh'`jhuh`'\\n'");
        let sym_pool = &mut SymPool::new();
        loop {
            match lexer.get_next_token(source_reader, sym_pool) {
                Ok(token) => {
                    if let TokenKind::EOF = token.kind {
                        break;
                    }
                    if let TokenKind::Ident(sym) = token.kind {
                        println!(
                            "idn|{:?}:[{}{}]",
                            sym_pool.resolve_ident(sym),
                            token.span.from,
                            token.span.to
                        );
                    } else if let TokenKind::String(sym) = token.kind {
                        println!(
                            "str|{:?}:[{}{}]",
                            sym_pool.resolve_string(sym),
                            token.span.from,
                            token.span.to
                        );
                    } else {
                        println!("{:?}:[{}{}]", token.kind, token.span.from, token.span.to);
                    }
                }
                Err(err) => {
                    println!("{:?}|[{}{}]", err.kind, err.span.from, err.span.to)
                }
            }
        }
    }
}
