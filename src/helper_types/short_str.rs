use std::{fmt, str::FromStr};

use crate::helper_types::Etiquette;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShortStr<const N: usize>([u8; N]);

impl<const N: usize> ShortStr<N> {
    pub const fn from_array(arr: [u8; N]) -> Self {
        Self(arr)
    }
}

impl<const N: usize> ShortStr<N> {
    pub fn new(str: &str) -> ShortStr<N> {
        let mut tab = [0; N];

        for (val, c) in tab.iter_mut().zip(str.chars()) {
            *val = c as u8;
        }

        ShortStr(tab)
    }
}

impl<const N: usize> FromStr for ShortStr<N> {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(ShortStr::new(s))
    }
}

impl<const N: usize> fmt::Display for ShortStr<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for v in self.0 {
            if v == 0 {
                break;
            }
            write!(f, "{}", v as char)?;
        }
        Ok(())
    }
}
impl<const N: usize> fmt::Debug for ShortStr<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        <Self as fmt::Display>::fmt(self, f)
    }
}

impl<const N: usize> From<&str> for ShortStr<N> {
    fn from(value: &str) -> Self {
        ShortStr::<N>::new(value)
    }
}

impl<const N: usize> From<String> for ShortStr<N> {
    fn from(value: String) -> Self {
        ShortStr::<N>::new(value.as_str())
    }
}

impl<const N: usize> Etiquette for ShortStr<N> {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}
