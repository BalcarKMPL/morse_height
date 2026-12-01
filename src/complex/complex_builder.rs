use std::collections::BTreeMap;
use crate::{algebra::field::Field, complex::CellLabel, helper_types::Etiquette};

#[derive(Debug, Clone)]
pub struct ComplexBuilder<E: Etiquette, F> {
    pub(super) bd: BTreeMap<CellLabel<E>, BTreeMap<CellLabel<E>, F>>,
}

impl<E: Etiquette, F: Field> Default for ComplexBuilder<E, F> {
    fn default() -> Self {
        Self { bd: Default::default() }
    }
}

impl<E: Etiquette, F: Field> ComplexBuilder<E, F> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_boundary(&mut self, coface: CellLabel<E>, face: CellLabel<E>, coefficient: F) {
        if coefficient.is_zero() { return; }
        if face.dim() + 1 != coface.dim() {
            panic!("The cell {} cannot be a face of {}", face, coface);
        }
        self.bd.entry(face).or_default();
        self.bd.entry(coface).or_default().insert(face, coefficient);
    }

    pub fn push_cell(&mut self, cell: CellLabel<E>) {
        self.bd.entry(cell).or_default();
    }

    pub fn check_boundary_operator(&self) -> Result<(), (CellLabel<E>, CellLabel<E>, F)> {
        for (c, cbd) in self.bd.iter() {
            let mut bdbd = BTreeMap::new();
            for (&bc, &coeff1) in cbd.iter() {
                for (&bbc, &coeff2) in self.bd.get(&bc).unwrap() {
                    *bdbd.entry(bbc).or_insert(F::zero()) += coeff1 * coeff2;
                }
            }

            for (&bbc, &coeff) in bdbd.iter() {
                if !coeff.is_zero() {
                    return Err((*c, bbc, coeff))
                }
            }
        }

        Ok(())
    }
}
