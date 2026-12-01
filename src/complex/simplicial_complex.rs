use std::{collections::BTreeSet, str::FromStr};

use crate::{complex::Simplex, helper_types::Etiquette};

#[derive(Debug, Clone)]
pub struct SimplicialComplex<E: Etiquette, const N: usize> {
    toplexes: Vec<Simplex<E, N>>,
}

impl<E: Etiquette, const N: usize> SimplicialComplex<E, N> {
    pub fn into_toplexes(self) -> std::vec::IntoIter<Simplex<E, N>> {
        self.toplexes.into_iter()
    }
}

impl<E: Etiquette, const N: usize> FromIterator<Simplex<E, N>> for SimplicialComplex<E, N> {
    fn from_iter<T: IntoIterator<Item = Simplex<E, N>>>(iter: T) -> Self {
        let iter = iter.into_iter();
        let mut res = Vec::new();

        for simplex in iter {
            // if res.iter().rev().any(|coface| simplex.is_face_of(coface)) {
            //     continue;
            // }
            res.push(simplex);
        }

        Self { toplexes: res }
    }
}

impl<E: Etiquette, const N: usize> FromStr for SimplicialComplex<E, N> {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();

        // Strip outer '[' and ']'
        let inner = trimmed
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .ok_or_else(|| s.to_string())?;

        let inner = inner.trim();

        // Handle an empty outer list like "[]" or "[   ]"
        if inner.is_empty() {
            return Ok(std::iter::empty().collect());
        }

        // Split on commas only at top-level depth (outside nested '[...]')
        let mut items = Vec::new();
        let mut depth: usize = 0;
        let mut start = 0;

        for (i, ch) in inner.char_indices() {
            match ch {
                '[' => depth += 1,
                ']' => {
                    depth = depth.checked_sub(1).ok_or_else(|| s.to_string())?;
                }
                ',' if depth == 0 => {
                    items.push(&inner[start..i]);
                    start = i + ch.len_utf8();
                }
                _ => {}
            }
        }

        // Unclosed '[' inside the outer list
        if depth != 0 {
            return Err(s.to_string());
        }

        items.push(&inner[start..]);

        // Delegate each top-level slice to S<E>::from_str
        items
            .into_iter()
            .map(|chunk| chunk.parse::<Simplex<E, N>>())
            .collect::<Result<SimplicialComplex<E, N>, _>>()
            .map_err(|_| s.to_string())
    }
}

impl<E: Etiquette, const N: usize> PartialEq for SimplicialComplex<E, N> {
    fn eq(&self, other: &Self) -> bool {
        let sb: BTreeSet<Simplex<E, N>> = self.toplexes.iter().copied().collect();
        let ob: BTreeSet<Simplex<E, N>> = other.toplexes.iter().copied().collect();

        sb == ob
    }
}

#[cfg(test)]
mod fromstr_test {
    use super::*;

    fn make_t<E: Etiquette>(rows: &[&[E]]) -> SimplicialComplex<E, 3> {
        rows.iter()
            .map(|row| row.iter().cloned().collect::<Simplex<E, 3>>())
            .collect()
    }

    #[test]
    fn standard_test() {
        assert_eq!(
            "[[1, 2], [3, 4, 5], [6]]".parse::<SimplicialComplex<i32, 3>>(),
            Ok(make_t(&[&[1, 2], &[3, 4, 5], &[6]]))
        );

        assert_eq!(
            "[[true, false], [true]]".parse::<SimplicialComplex<bool, 3>>(),
            Ok(make_t(&[&[true, false], &[true]]))
        );
    }

    #[test]
    fn whitespaces_test() {
        let input = " \n\t [ \n  [ 10 , 20 ] , \t [  -30 , \n 40 ] \t ] \n ";
        assert_eq!(
            input.parse::<SimplicialComplex<i32, 3>>(),
            Ok(make_t(&[&[10, 20], &[-30, 40]]))
        );

        // Compact with zero whitespace
        assert_eq!(
            "[[1,2],[3,4]]".parse::<SimplicialComplex<i32, 3>>(),
            Ok(make_t(&[&[1, 2], &[3, 4]]))
        );
    }

    #[test]
    fn ill_commas_test() {
        let cases = [
            "[[1, 2], [3, 4],]",   // trailing outer comma
            "[, [1, 2]]",          // leading outer comma
            "[[1, 2], , [3, 4]]",  // empty outer element
            "[,]",                 // single comma inside outer brackets
            "[[1, 2,], [3, 4]]",   // trailing inner comma
            "[[1, , 2], [3, 4]]",  // double inner comma
        ];

        for input in cases {
            assert_eq!(
                input.parse::<SimplicialComplex<i32, 3>>(),
                Err(input.to_string()),
                "Expected comma error for: {input:?}"
            );
        }
    }
}