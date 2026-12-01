use std::{fmt::{Display}, str::FromStr};

use crate::helper_types::Etiquette;

#[derive(Copy, Clone, Debug, PartialEq, PartialOrd, Eq, Ord)]
pub struct IndexedChar {
    c: char,
    index: usize,
}

impl From<(char, usize)> for IndexedChar {
    fn from(value: (char, usize)) -> Self {
        IndexedChar {
            c: value.0,
            index: value.1,
        }
    }
}

impl Display for IndexedChar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.c, self.index)
    }
}

impl FromStr for IndexedChar {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s[0..1].parse::<u32>() {
            Ok(_) => return Err(s.to_owned()),
            Err(_) => { }
        }

        let c: char = s[0..1].parse().unwrap();

        match s[1..].parse::<usize>() {
            Ok(index) => Ok(IndexedChar { c, index }),
            Err(_) => Err(s.to_owned()),
        }
    }
}

impl Etiquette for IndexedChar {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}{}", self.c, self.index)
    }
}
