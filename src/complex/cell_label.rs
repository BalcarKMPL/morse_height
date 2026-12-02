use std::{cmp::Ordering, fmt::{Display, Debug}};

use crate::helper_types::Etiquette;

#[derive(Clone, Copy)]
pub struct CellLabel<E>(usize, E);

impl<E: Etiquette> CellLabel<E> {
    pub fn new(dim: usize, label: E) -> CellLabel<E> {
        CellLabel(dim, label)
    }

    pub fn name(&self) -> &E {
        &self.1
    }

    pub fn dim(&self) -> usize {
        self.0
    }
}

fn comp<E: Etiquette>(c1: &CellLabel<E>, c2: &CellLabel<E>) -> Ordering {
    c1.dim().cmp(&c2.dim()).then(c1.name().cmp(c2.name()))
}

impl<E: Etiquette> PartialEq for CellLabel<E> {
    fn eq(&self, other: &Self) -> bool {
        comp(self, other).is_eq()
    }
}

impl<E: Etiquette> Eq for CellLabel<E> {

}

impl<E: Etiquette> PartialOrd for CellLabel<E> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl<E: Etiquette> Ord for CellLabel<E> {
    fn cmp(&self, other: &Self) -> Ordering {
        comp(self, other)
    }
}

impl<E: Etiquette> Display for CellLabel<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.1.print(f)
    }
}

impl<E: Etiquette> Debug for CellLabel<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.1.print(f)
    }
}

impl<Q: Into<E>, E: Etiquette> From<(usize, Q)> for CellLabel<E> {
    fn from(value: (usize, Q)) -> Self {
        CellLabel::new(value.0, value.1.into())
    }
}
