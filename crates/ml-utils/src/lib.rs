use std::{fmt::Display, num::NonZeroUsize};

use string_interner::{
    StringInterner,
    backend::StringBackend,
    symbol::{self, SymbolU32},
};

#[derive(Clone, Copy, Debug)]
pub struct Position {
    /// 列
    column: NonZeroUsize,
    /// 行
    row: NonZeroUsize,
}

impl Position {
    pub fn new(row: usize, column: usize) -> Option<Self> {
        if row == 0 || column == 0 {
            None
        } else {
            // SAFETY: `row` and `column` will never be `0`.
            unsafe {
                Some(Self {
                    row: NonZeroUsize::new_unchecked(row),
                    column: NonZeroUsize::new_unchecked(column),
                })
            }
        }
    }
    pub fn inc_row(&mut self) -> &mut Self {
        self.row = self.row.saturating_add(1);
        self
    }

    pub fn inc_column(&mut self) -> &mut Self {
        self.column = self.column.saturating_add(1);
        self
    }
    pub fn clear_column(&mut self) -> &mut Self {
        // SAFTEY: `column` will never be `0`.
        self.column = unsafe { NonZeroUsize::new_unchecked(1) };
        self
    }
}
impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.column, self.row)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub from: Position,
    pub to: Position,
}

impl Span {
    pub fn new(from: Position, to: Position) -> Self {
        Self { from, to }
    }
}

impl Display for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.from, self.to)
    }
}

pub type Sym = symbol::SymbolU32;
pub struct SymPool {
    ident_pool: StringInterner<StringBackend<SymbolU32>>,
    string_pool: StringInterner<StringBackend<SymbolU32>>,
}

impl SymPool {
    pub fn new() -> Self {
        let ident_pool = StringInterner::new();
        let string_pool = StringInterner::new();
        Self {
            ident_pool,
            string_pool,
        }
    }

    #[inline(always)]
    pub fn get_or_intern_ident<T>(&mut self, string: T) -> Sym
    where
        T: AsRef<str>,
    {
        self.ident_pool.get_or_intern(string)
    }

    #[inline(always)]
    pub fn get_ident<T>(&mut self, string: T) -> Option<Sym>
    where
        T: AsRef<str>,
    {
        self.ident_pool.get(string)
    }

    #[inline(always)]
    pub fn get_or_intern_ident_static(&mut self, string: &'static str) -> Sym {
        self.ident_pool.get_or_intern_static(string)
    }

    #[inline(always)]
    pub fn get_or_intern_string<T>(&mut self, string: T) -> Sym
    where
        T: AsRef<str>,
    {
        self.string_pool.get_or_intern(string)
    }

    #[inline(always)]
    pub fn get_string<T>(&mut self, string: T) -> Option<Sym>
    where
        T: AsRef<str>,
    {
        self.string_pool.get(string)
    }

    #[inline(always)]
    pub fn get_or_intern_string_static(&mut self, string: &'static str) -> Sym {
        self.string_pool.get_or_intern_static(string)
    }

    #[inline(always)]
    pub fn resolve_ident(&mut self, sym: Sym) -> Option<&str> {
        self.ident_pool.resolve(sym)
    }
     #[inline(always)]
    pub fn resolve_string(&mut self, sym: Sym) -> Option<&str> {
        self.string_pool.resolve(sym)
    }
}
