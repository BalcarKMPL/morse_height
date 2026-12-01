use std::fmt::Display;

use crate::{algebra::{Matrix, field::Field}, complex::{Complex, PartialFilter}, helper_types::{DAG, Etiquette}};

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
        Ok(Self { ordering: cells_order.get_buffer(), complex })

        // let (complex, cells_order) = value.into();
        // let n = complex.len();
        // let order = cells_order.sequence();
        // assert_eq!(order.len(), n);
        // let mut result = Matrix::fill(n, n, F::zero());
        // let (matrix, cells) = complex.into();
        // let mut cell_labels = cells.clone();

        // for i in 0..n {
        //     cell_labels[i] = cells[order[i]];
        //     for j in 0..n {
        //         *result.get_mut(i, j) = *matrix.get(order[i], order[j]);
        //     }
        // }

        // Ok(Self { cell_labels, matrix: result })
    }
}

impl<'a, E: Etiquette, F: Field> FilteredComplex<'a, E, F> {
    // pub fn depth_poset_height(&self) -> usize {
    //     let ( p1, b1) = self.matrix.dp_alg_1();
    //     let (_p2, b2) = self.matrix.clone().dp_alg_2();

    //     let dag = DAG::new(p1, b1, b2);

    //     dag.longest_path_length()
    // }

    pub fn matricies(&self) -> Vec<Matrix<F>> {
        let max_dim = self.complex.cells().last().map(|c| c.dim()).unwrap_or(0);

        let (dim_indicies, sizes_by_dim): (Vec<usize>, Vec<usize>) = {
            let mut counts = vec![0usize; max_dim + 1];

            let dim_indexes = self.ordering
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

        // validating dim_indexes
        // println!("BEGINNING OF Validating dim_indexes");
        // println!("dim_indicies = {:?}", dim_indicies);
        for idx in 0..self.complex.len() {
            let cell = self.complex.cells()[self.ordering[idx]];
            let target_idx = (0..idx).map(|i| self.complex.cells()[self.ordering[i]].dim()).filter(|d| *d == cell.dim()).count();
            let actual_idx = dim_indicies[idx];
            // println!("{cell}");
            // println!("{actual_idx}");
            // println!("{target_idx}");
            // println!();
            assert_eq!(actual_idx, target_idx);
        }
        // println!("END OF Validating dim_indexes");
        
        let mut matricies = Vec::with_capacity(max_dim);
        for [nof_rows, nof_cols] in sizes_by_dim.array_windows() {
            matricies.push(Matrix::fill(*nof_rows, *nof_cols, F::zero()));
        }

        // println!("ordering = {:?}", self.ordering);

        // println!("BEG");
        for i in 0..self.complex.len() {
            for j in 0..self.complex.len() {
                // println!("(i, j) = ({i}, {j})"); 
                // println!("({}, {})", self.complex.cells()[self.ordering[i]], self.complex.cells()[self.ordering[j]]);

                let coeff = *self.complex.matrix().get(self.ordering[i], self.ordering[j]);
                if coeff.is_zero() { continue; }
                let d = self.complex.cells()[self.ordering[i]].dim();

                *matricies[d].get_mut(dim_indicies[i], dim_indicies[j]) = coeff;
            }
        }
        // println!("END");

        matricies
    }

    pub fn depth_poset_height(&self) -> usize {
        self.matricies().into_iter().enumerate().map(|(_dim, matrix)| {
            // println!("Depth poset of dims {},{}", dim, dim+1);

            // println!("{}", matrix);

            // for d in dim..(dim+2) {
            //     // let mut i = 0;
            //     for idx in self.ordering.iter().copied() {
            //         if self.complex.cells()[idx].dim() != d { continue; }
            //         // println!("{} -> {}", i, self.complex.cells()[idx]);
            //         // i += 1;
            //     }
            // }

            let ( p1, b1) = matrix.dp_alg_1();
            let (_p2, b2) = matrix.dp_alg_2();

            // println!("p1 = {:?}\n", p1);
            // println!("b1 = {:?}\n", b1);
            // println!("b2 = {:?}\n", b2);
            let dag = DAG::new(p1, b1, b2);
            // println!("{}", dag);
            // println!();

            dag.longest_path_len()
        }).max().unwrap_or(0)
    }
}

impl<'a, E: Etiquette, F: Field> Display for FilteredComplex<'a, E, F> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for idx in &self.ordering {
            write!(f, "{}, ", self.complex.cells()[*idx])?;
        }
        Ok(())
    }
}