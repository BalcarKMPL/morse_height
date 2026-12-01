use std::fmt::Display;

use itertools::Itertools;

use crate::{algebra::field::Field, complex::{CellLabel, Complex}, helper_types::{Etiquette, SequenceBuilder}};

#[derive(Debug, Clone)]
pub struct PartialFilter<'a, E: Etiquette, F: Field> {
    complex: &'a Complex<E, F>,
    cells: SequenceBuilder<usize>,
    remaining_cells_by_dim: Vec<usize>,
    is_pushed: Vec<bool>,
}

impl<'a, E: Etiquette, F: Field> PartialFilter<'a, E, F> {
    pub fn new(complex: &'a Complex<E, F>) -> Self {
        let mut remaining_cells_by_dim = Vec::with_capacity(7);
        for c in complex.cells() {
            while remaining_cells_by_dim.len() <= c.dim() { remaining_cells_by_dim.push(0); }
            remaining_cells_by_dim[c.dim()] += 1;
        }
        let is_pushed = vec![false; complex.len()];
        PartialFilter { 
            complex, 
            cells: SequenceBuilder::new((0..complex.len()).collect()), 
            remaining_cells_by_dim, 
            is_pushed
        }
    }

    pub fn not_admissible(&self, cell_temp_idx: usize, k_real_idx: &Vec<usize>) -> bool {
        let z_real_idx = self.real_idx(cell_temp_idx);
        let x_real_idx = {
            match self.cells.sequence().iter().rev().find(|x| !self.complex.matrix().get(**x, z_real_idx).is_zero()) {
                Some(x) => *x,
                None => return false,
            }
        };
        if !k_real_idx.contains(&x_real_idx) { return false; }

        match self.cells.sequence().iter().rev().find(|z2| !self.complex.matrix().get(x_real_idx, **z2).is_zero()) {
            Some(_) => false,
            None => true,
        }
    }

    pub fn cells(&self) -> &[CellLabel<E>] {
        self.complex.cells()
    }

    pub fn is_full(&self) -> bool {
        self.cells.len() == self.complex.len()
    }

    pub fn real_idx(&self, idx: usize) -> usize {
        self.cells.remaining()[idx]
    }

    pub fn remaining(&self) -> &[usize] {
        self.cells.remaining()
    }

    pub fn working_tail_dim(&self) -> Option<usize> {
        self.remaining_cells_by_dim.iter().position(|v| *v != 0)
    }

    pub fn assert_filter_condition(&self) -> bool {
        for i in 0..self.cells.sequence().len() {
            for j in 0..i {
                let c_i = self.cells.sequence()[i];
                let c_j = self.cells.sequence()[j];
                assert!(self.complex.matrix().get(c_i, c_j).is_zero());
            }
        }
        true
    }

    pub fn all_crit_candidates(&self, result: &mut Vec<usize>) {
        let dim = {
            match self.working_tail_dim() {
                Some(d) => d,
                None => return,
            }
        };

        'outer: for ss_idx in 0..self.cells.remaining().len()  {
            let real_idx = self.cells.remaining()[ss_idx];
            // debug_println!("Checking ({}, {}), so {}", ss_idx, real_idx, self.cells()[real_idx]);
            if self.complex.cells()[real_idx].dim() != dim {
                continue;
            }
            for (i, _) in self.complex.matrix().nonzero_entries_of_column(real_idx) {
                // debug_println!("\n {} is pushed = {}", i, self.is_pushed[i]);
                if !self.is_pushed[i] {
                    continue 'outer;
                }
            }
            result.push(ss_idx);
        }
    }

    pub fn all_pair_candidates(&self, result: &mut Vec<(usize, usize)>) {
        let dim = { 
            match self.working_tail_dim() {
                None => return,
                Some(d) => d,
            }
        };

        'outer: for ss_head_idx in 0..self.cells.remaining().len()  {
            let real_head_idx = self.remaining()[ss_head_idx];
            if self.complex.cells()[real_head_idx].dim() != dim + 1 {
                continue;
            }
            match self.complex.matrix().nonzero_entries_of_column(real_head_idx).filter(|(i, _)| !self.is_pushed[*i]).exactly_one() {
                Err(_) => continue 'outer,
                Ok((real_tail_idx, _)) => {
                    match self.complex.matrix().nonzero_entries_of_column(real_tail_idx).filter(|(i, _)| !self.is_pushed[*i]).next() {
                        Some(_) => continue 'outer,
                        None => {
                            result.push((self.cells.find_idx_of_remaining(&real_tail_idx).unwrap(), ss_head_idx));
                        },
                    }
                },
            }
        }
    }

    // pub fn pairs_candidates(&self) -> impl Iterator<Item = (usize, usize)> {
    //     // let d = self.cells.sequence().len();
    //     self.complex.pairs_iter(self.cells.remaining(), self.working_tail_dim().unwrap())

    //     // self.cells
    //     //     .remaining_elements()
    //     //     .shuffled_iter()
    //     //     .map(|(j_idx, j)| (j_idx, *j))
    //     //     .filter_map(|(j_idx, j)| {
    //     //         let i = self.complex.matrix
    //     //             .nonzero_entries_of_column(j)
    //     //             .map(|(i, _)| i)
    //     //             .filter(|i| 
    //     //                 !self.is_pushed[*i]
    //     //             )
    //     //             .exactly_one().ok()?;
    //     //         let i_idx = self.cells
    //     //             .remaining_elements()
    //     //             .iter()
    //     //             .position(|v| *v == i)
    //     //             .expect(
    //     //                 "It should be here ehhhhh nfsjancksdnjfsdnc :<<<<<"
    //     //             );
    //     //         Some((i_idx, j_idx))
    //     //     })
    // }

    // pub fn crits_candidates(&self) -> impl Iterator<Item = usize> {
    //     // let d = self.cells.sequence().len();
    //     self.complex.crits_iter(self.cells.remaining(), self.working_tail_dim().unwrap())

    //     // self.cells
    //     //     .remaining_elements()
    //     //     .shuffled_iter()
    //     //     .map(|(j_idx, j)| (j_idx, *j)) 
    //     //     // (index in TwoSeqs, index in &[CellLabel] in complex)
    //     //     .filter(|(_, j)|
    //     //         self.complex.matrix
    //     //             .nonzero_entries_of_column(*j)
    //     //             .all(|(i, _)| 
    //     //                 self.is_pushed[i]
    //     //             )
    //     //     )
    //     //     .map(|(j_idx, _)| j_idx)
    // }

    pub fn push_crit(&mut self, crit_idx: usize) {
        // println!("crit_idx = {}", crit_idx);
        // println!("{:?}", self.remaining_cells_by_dim);

        let real_crit_idx = self.cells.remaining()[crit_idx];
        self.is_pushed[real_crit_idx] = true;
        let dim = self.cells()[real_crit_idx].dim();
        let counter = &mut self.remaining_cells_by_dim[dim];
        *counter = counter.strict_sub(1);

        self.cells.push(crit_idx);
    }

    pub fn push_pair(&mut self, (tail_idx, head_idx): (usize, usize)) {
        // println!("pair_idx = ({}, {})", tail_idx, head_idx - 1);
        // println!("{:?}", self.remaining_cells_by_dim);

        let real_tail_idx = self.cells.remaining()[tail_idx];
        self.is_pushed[real_tail_idx] = true;
        let tail_dim = self.cells()[real_tail_idx].dim();
        let tail_counter = &mut self.remaining_cells_by_dim[tail_dim];
        *tail_counter = tail_counter.strict_sub(1);

        let real_head_idx = self.cells.remaining()[head_idx];
        self.is_pushed[real_head_idx] = true;
        let head_dim = self.cells()[real_head_idx].dim();
        let head_counter = &mut self.remaining_cells_by_dim[head_dim];
        *head_counter = head_counter.strict_sub(1);

        if tail_idx < head_idx {
            self.cells.push(tail_idx);
            self.cells.push(head_idx - 1);
        } else if head_idx < tail_idx && head_idx != 0 {
            self.cells.push(tail_idx);
            self.cells.push(head_idx - 1);
        } else if head_idx < tail_idx && head_idx == 0 {
            self.cells.push(tail_idx);
            self.cells.push(tail_idx - 1);
        } else {
            unreachable!("
                \ntail_idx = {tail_idx} = {}
                \nhead_idx = {head_idx} = {}
                \nfilter = {self}
                ", 
                self.cells()[self.cells.sequence().len() + self.remaining()[tail_idx]], 
                self.cells()[self.cells.sequence().len() + self.remaining()[head_idx]]);
        }
    }
}

impl<'a, E: Etiquette, F: Field> Into<(&'a Complex<E, F>, SequenceBuilder<usize>)> for PartialFilter<'a, E, F> {
    fn into(self) -> (&'a Complex<E, F>, SequenceBuilder<usize>) {
        (self.complex, self.cells)
    }
}

impl<'a, E: Etiquette, F: Field> Display for PartialFilter<'a, E, F> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cap = 100;

        write!(f, "Inserted: ")?;
        if self.cells.sequence().len() > cap {
            for i in self.cells.sequence().iter().take(cap) {
                write!(f, "{}, ", self.complex.cells()[*i])?;
            }
            write!(f, "... and {} more", self.cells.sequence().len() - cap)?;
            writeln!(f)?;
        } else {
            for i in self.cells.sequence() {
                write!(f, "{}, ", self.complex.cells()[*i])?;
            }
            writeln!(f)?;
        }
        write!(f, "Remaining: ")?;
        if self.cells.remaining().len() > cap {
            for i in self.cells.remaining().iter().take(cap) {
                write!(f, "{}, ", self.complex.cells()[*i])?;
            }
            write!(f, "... and {} more", self.cells.remaining().len() - cap)?;
            writeln!(f)?;
        } else {
            for i in self.cells.remaining() {
                write!(f, "{}, ", self.complex.cells()[*i])?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}