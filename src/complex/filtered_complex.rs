use std::fmt::Display;
use itertools::Itertools;

use crate::{
    algebra::{field::Field, Matrix},
    complex::{Complex, PartialFilter},
    helper_types::{Etiquette, DAG},
};

pub struct FilteredComplex<'a, E: Etiquette, F: Field> {
    ordering: Box<[usize]>,
    complex: &'a Complex<E, F>,
}

impl<'a, E: Etiquette, F: Field> TryFrom<PartialFilter<'a, E, F>> for FilteredComplex<'a, E, F> {
    type Error = PartialFilter<'a, E, F>;

    fn try_from(value: PartialFilter<'a, E, F>) -> Result<Self, Self::Error> {
        if !value.is_full() {
            return Err(value);
        }

        let (complex, cells_order) = value.into();
        Ok(Self {
            ordering: cells_order.get_buffer(),
            complex,
        })
    }
}

impl<'a, E: Etiquette, F: Field> FilteredComplex<'a, E, F> {
    pub fn matricies(&self) -> Vec<Matrix<F>> {
        let max_dim = self.complex.cells().last().map(|c| c.dim()).unwrap_or(0);

        let (dim_indicies, sizes_by_dim): (Vec<usize>, Vec<usize>) = {
            let mut counts = vec![0usize; max_dim + 1];

            let dim_indexes = self
                .ordering
                .iter()
                .map(|i| self.complex.cells()[*i])
                .map(|cell| {
                    let key = cell.dim();
                    let prior = counts[key];
                    counts[key] += 1;
                    prior
                })
                .collect();

            (dim_indexes, counts)
        };

        let mut matricies = Vec::with_capacity(max_dim);
        for [nof_rows, nof_cols] in sizes_by_dim.array_windows() {
            matricies.push(Matrix::fill(*nof_rows, *nof_cols, F::zero()));
        }

        for i in 0..self.complex.len() {
            for j in 0..self.complex.len() {
                let coeff = *self
                    .complex
                    .matrix()
                    .get(self.ordering[i], self.ordering[j]);
                if coeff.is_zero() {
                    continue;
                }
                let d = self.complex.cells()[self.ordering[i]].dim();

                *matricies[d].get_mut(dim_indicies[i], dim_indicies[j]) = coeff;
            }
        }

        matricies
    }

    // this function uses the fact that the height of a filter
    // can be computed using the induced `depth poset`
    // we stick to this implementation due to performance reasons
    pub fn height(&self) -> usize {
        self.matricies()
            .into_iter()
            .map(|matrix| {
                let (p1, b1) = matrix.dp_alg_1();
                let (_p2, b2) = matrix.dp_alg_2();

                let dag = DAG::new(p1, b1, b2);

                dag.longest_path_len()
            })
            .max()
            .unwrap_or(0)
    }
}

impl<'a, E: Etiquette, F: Field> Display for FilteredComplex<'a, E, F> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cells = self.complex.cells();
        write!(
            f,
            "[{}]",
            self.ordering.iter().map(|&i| &cells[i]).format(", ")
        )
    }
}
