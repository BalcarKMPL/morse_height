use std::{fmt::Debug, str::FromStr};

pub trait Etiquette: Debug + Ord + Copy + FromStr + Send + Sync {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result;
    fn etiquette_to_string(&self) -> String {
        let mut s = String::new();
        self.print(&mut s).unwrap();
        s
    }
}

impl Etiquette for u8 {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for u16 {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for u32 {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for u64 {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for u128 {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for usize {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for i8 {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for i16 {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for i32 {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for i64 {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for i128 {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for isize {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for bool {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Etiquette for char {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}
