use std::fmt::Display;

use crate::{algebra::{Matrix, field::Field}, complex::{CellLabel, ComplexBuilder}, helper_types::{Etiquette, IndexedChar}};

#[derive(Debug, Clone)]
pub struct Complex<E: Etiquette, F: Field> {
    pub(super) cell_labels: Vec<CellLabel<E>>,
    pub(super) matrix: Matrix<F>,
}

impl<E: Etiquette, F: Field> TryFrom<ComplexBuilder<E, F>> for Complex<E, F> {
    type Error = (ComplexBuilder<E, F>, (CellLabel<E>, CellLabel<E>, F));

    fn try_from(value: ComplexBuilder<E, F>) -> Result<Self, Self::Error> {
        let res = value.check_boundary_operator();
        if let Err(v) = res {
            return Err((value, v));
        }

        let bd = value.bd;
        let cell_labels: Vec<CellLabel<E>> = bd.keys().copied().collect();
        let mut matrix = Matrix::zero(cell_labels.len(), cell_labels.len());

        for (j, coface) in cell_labels.iter().copied().enumerate() {
            for (i, face) in cell_labels.iter().copied().enumerate() {
                let temp = bd.get(&coface).unwrap().get(&face).copied().unwrap_or(F::zero());
                *matrix.get_mut(i, j) = temp;
            }
        }

        Ok(Self { cell_labels, matrix })
    }
}

impl<E: Etiquette, F: Field> Display for Complex<E, F> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for c in &self.cell_labels {
            write!(f, "{}, ", c)?;
        }
        writeln!(f, "\n{}", &self.matrix)
    }
}

impl<F: Field> Complex<IndexedChar, F> {
    /// given a matrix m it returns a complex such that:
    ///  - a matrix 2-boundary matrix is equal to m
    ///  - all other matricies are zero
    pub fn bidimensional_complex(m: Matrix<F>) -> Self {
        let nof_faces = m.nof_rows();
        let nof_cofaces = m.nof_cols();
        let n = nof_faces + nof_cofaces;

        let mut result = Matrix::fill(n, n, F::zero());
        for i in 0..nof_faces  {
            for j in 0..nof_cofaces  {
                *result.get_mut(i, j + nof_faces) = *m.get(i, j);
            }
        }

        let mut cells = Vec::with_capacity(nof_faces + nof_cofaces);
        for i in 0..nof_faces {
            cells.push(CellLabel::new(1, ('s', i).into()));
        }
        for j in 0..nof_cofaces {
            cells.push(CellLabel::new(2, ('t', j).into()));
        }

        Self { cell_labels: cells, matrix: result }
    }
}

impl<E: Etiquette, F: Field> Complex<E, F> {
    pub fn len(&self) -> usize {
        self.cell_labels.len()
    }

    pub fn matrix(&self) -> &Matrix<F> {
        &self.matrix
    }

    pub fn cells(&self) -> &[CellLabel<E>] {
        self.cell_labels.as_slice()
    }

    pub fn dim(&self) -> usize {
        self.cell_labels.iter().map(|c| c.dim()).max().unwrap_or(0usize)
    }

    pub fn pairs_cap(&self) -> usize {
        self.crits_cap() / 2
    }

    pub fn crits_cap(&self) -> usize {
        let mut beg = 0;
        let mut current_max = 0;
        for end in 0..self.len() {
            if self.cell_labels[beg].dim() != self.cell_labels[end].dim() {
                current_max = current_max.max(end - beg);
                beg = end;
            }
        }
        current_max.max(self.cell_labels.len() - beg)
    }
}

impl<'a, E: Etiquette, F: Field> Into<(&'a Matrix<F>, &'a Vec<CellLabel<E>>)> for &'a Complex<E, F> {
    fn into(self) -> (&'a Matrix<F>, &'a Vec<CellLabel<E>>) {
        (&self.matrix, &self.cell_labels)
    }
}
