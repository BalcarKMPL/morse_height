use super::field::Field;
use std::fmt::Display;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matrix<T> {
    buf: Vec<T>,
    nof_rows: usize,
    nof_cols: usize,
}
pub type BDPair = (usize, usize);
pub type Edge = (usize, usize);

impl<T> Matrix<T> {
    pub const fn nof_rows(&self) -> usize {
        self.nof_rows
    }

    pub const fn nof_cols(&self) -> usize {
        self.nof_cols
    }

    pub const fn col_len(&self) -> usize {
        self.nof_rows()
    }

    pub const fn row_len(&self) -> usize {
        self.nof_cols()
    }

    pub const fn shape(&self) -> (usize, usize) {
        (self.nof_rows(), self.nof_cols())
    }

    // we can convert it into option unwrap (unchecked xD)
    fn ind(&self, row: usize, col: usize) -> usize {
        debug_assert!(row < self.nof_rows() && col < self.nof_cols(),
            "Tried to access element ({}, {}) of matrix of sizes {} x {}",
            row, col, self.nof_rows(), self.nof_cols()
        );
        self.nof_rows() * col + row
    }

    pub fn get(&self, row: usize, col: usize) -> &T {
        &self.buf[self.ind(row, col)]
    }

    pub fn get_mut(&mut self, row: usize, col: usize) -> &mut T {
        let idx = self.ind(row, col);
        &mut self.buf[idx]
    }

    pub fn try_from_buffer(
        nof_rows: usize,
        nof_cols: usize,
        buffer: impl Iterator<Item = T>,
    ) -> Option<Self> {
        let buf = buffer.collect::<Vec<_>>();

        (nof_rows * nof_cols == buf.len()).then(|| Self {
            nof_rows,
            nof_cols,
            buf,
        })
    }

    pub fn from_buffer(nof_rows: usize, nof_cols: usize, buffer: impl Iterator<Item = T>) -> Self {
        Self::try_from_buffer(nof_rows, nof_cols, buffer)
            .unwrap_or_else(|| panic!("Buffer length different from {nof_rows} * {nof_cols}"))
    }

    pub fn from_matrix<U>(matrix: Matrix<U>) -> Self
    where
        T: From<U>,
    {
        Self {
            nof_rows: matrix.nof_rows,
            nof_cols: matrix.nof_cols,
            buf: matrix.buf.into_iter().map(T::from).collect::<Vec<_>>(),
        }
    }
}

impl<T: Display> Matrix<T> {
    pub fn to_masked_string(&self, row_mask: &[bool], col_mask: &[bool]) -> String {
        let max_len: usize = self
            .buf
            .iter()
            .map(|entry| entry.to_string().len())
            .max()
            .unwrap_or(0);
        let pad_string = |mut s: String| {
            let len = s.len();
            for _ in len..max_len {
                s.push(' ');
            }
            s
        };
        (0..self.nof_rows())
            .map(|i| {
                (0..self.nof_cols())
                    .map(|j| {
                        pad_string(if row_mask[i] && col_mask[j] {
                            self.get(i, j).to_string()
                        } else {
                            "*".to_string()
                        })
                    })
                    .collect::<Vec<String>>()
                    .join(" ")
            })
            .collect::<Vec<String>>()
            .join("\n")
    }
}

// BF : I assume this can be slow
impl<T: Display> Display for Matrix<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "{}",
            self.to_masked_string(&vec![true; self.nof_rows()], &vec![true; self.nof_cols()])
        )
    }
}

impl<T: Clone> Matrix<T> {
    pub fn fill(nof_rows: usize, nof_cols: usize, v: T) -> Self {
        Self {
            buf: (0..nof_rows * nof_cols)
                .map(|_| v.clone())
                .collect::<Vec<_>>(),
            nof_rows,
            nof_cols,
        }
    }

    pub fn transpose(&self) -> Self {
        let mut buf_tr = unsafe {
            let mut buf_tr = Vec::with_capacity(self.buf.len());
            buf_tr.set_len(self.buf.len());
            buf_tr
        };

        let mut idx = 0;
        for row in 0..self.nof_rows() {
            for col in 0..self.nof_cols() {
                buf_tr[idx] = self.get(row, col).clone();
                idx += 1;
            }
        }

        Self {
            nof_rows: self.nof_cols(),
            nof_cols: self.nof_rows(),
            buf: buf_tr,
        }
    }

    // for matrix A with m rows and n cols returns matrix A' such that A'[j][i] = A[m - i][n - j]
    pub fn poincare_transform(&self) -> Self {
        let mut buf_tr = unsafe {
            let mut buf_tr = Vec::with_capacity(self.buf.len());
            buf_tr.set_len(self.buf.len());
            buf_tr
        };

        let mut idx = 0;
        for row in (0..self.nof_rows()).rev() {
            for col in (0..self.nof_cols()).rev() {
                buf_tr[idx] = self.get(row, col).clone();
                idx += 1;
            }
        }

        Self {
            nof_rows: self.nof_cols(),
            nof_cols: self.nof_rows(),
            buf: buf_tr,
        }
    }
}

impl<T: Clone + Eq> Matrix<T> {
    // computes all the matrices of a given shape which elements
    // are taken from the entries slice
    // the caller ensures that entries are non-empty and all distinct.
    pub fn from_entries_all(
        nof_rows: usize,
        nof_cols: usize,
        entries: &[T],
    ) -> impl Iterator<Item = Self> + '_ {
        let initial_matrix = Self::fill(
            nof_rows,
            nof_cols,
            entries
                .first()
                .expect("The entries slice should not ber empty")
                .clone(),
        );
        let next_matrix = |prev_matrix: &Self| -> Option<Self> {
            let last: &T = entries.last().expect("The last entry must exist");

            let greatest_nonlast_idx: usize = prev_matrix
                .buf
                .iter()
                .enumerate()
                .filter_map(|(idx, entry)| (entry != last).then_some(idx))
                .last()?;

            // entries[in_entries_idx] = prev_matrix.buf[greatest_nonlast_idx]
            let in_entries_idx = entries
                .iter()
                .enumerate()
                .find_map(|(idx, entry)| {
                    (*entry == prev_matrix.buf[greatest_nonlast_idx]).then_some(idx)
                })
                .expect("The in_entries_idx is always defined");

            let mut next_matrix = prev_matrix.clone();
            // in_entries_idx is by definition not the last one
            next_matrix.buf[greatest_nonlast_idx] = entries[in_entries_idx + 1].clone();

            let first = entries.first().expect("The first entry must exist");
            next_matrix.buf[greatest_nonlast_idx + 1..]
                .iter_mut()
                .for_each(|entry| {
                    *entry = first.clone();
                });

            Some(next_matrix)
        };

        std::iter::successors(Some(initial_matrix), next_matrix)
    }
}

impl<F: Field> Matrix<F> {
    pub fn zero(nof_rows: usize, nof_cols: usize) -> Self {
        Self::fill(nof_rows, nof_cols, F::zero())
    }

    pub fn id(n: usize) -> Self {
        let mut out = Self::zero(n, n);
        for i in 0..n {
            *out.get_mut(i, i) = F::one();
        }
        out
    }

    pub fn nonzero_entries_of_column(&self, column: usize) -> impl DoubleEndedIterator<Item = (usize, &F)> {
        (0..self.nof_rows)
            .map(move |i| 
                (i, self.get(i, column))
            )
            .filter(|(_, v)| 
                !v.is_zero()
            )
    }

    pub fn add_row_mult(&mut self, source: usize, target: usize, scalar: F) {
        debug_assert!(source < self.nof_rows());
        debug_assert!(target < self.nof_rows());
        //         println!("adding row {source} multiplied by {scalar} to row {target}");

        for col in 0..self.row_len() {
            let coeff = scalar * (*self.get(source, col));
            *self.get_mut(target, col) += coeff;
        }
    }

    pub fn add_col_mult(&mut self, source: usize, target: usize, scalar: F) {
        debug_assert!(source < self.nof_cols());
        debug_assert!(target < self.nof_cols());

        for row in 0..self.nof_rows() {
            let coeff = scalar * (*self.get(row, source));
            *self.get_mut(row, target) += coeff;
        }
    }

    // NAIVE VERSION -- literally copy of the algorithms 1 and 2 in PDF

    // first nonzero entry in the last nonzero row
    pub fn frst_nonz_last_nonz_row(
        &self,
        row_mask: &[bool],
        col_mask: &[bool],
    ) -> Option<(usize, usize)> {
        (0..self.nof_rows())
            .filter(|&row| row_mask[row])
            .filter_map(|row| {
                // for a fixed row get the first element
                (0..self.nof_cols())
                    .filter(|&col| col_mask[col])
                    .map(move |col| (row, col))
                    .filter(|&(row, col)| *self.get(row, col) != F::zero())
                    .next()
            })
            // .next_back()
            .last() // get last nonzero row
                    // .map(|pair| {println!("YAY : {:?}", &pair); pair})
    }

    // last nonzero entry in the first nonzero column
    pub fn last_nonz_frst_nonz_col(
        &self,
        row_mask: &[bool],
        col_mask: &[bool],
    ) -> Option<(usize, usize)> {
        (0..self.nof_cols())
            .filter(|&col| col_mask[col])
            .filter_map(|col| {
                (0..self.nof_rows()) // for a fixed col get the last element
                    .filter(|&row| row_mask[row])
                    .map(move |row| (row, col))
                    // .inspect(|&(row, col)| { println!("A[{row}][{col}] = {}",self.get(row, col) ); })
                    .filter(|&(row, col)| *self.get(row, col) != F::zero())
                    .last()
            })
            .next() // get first nonzero column
                    // .map(|pair| {println!("YAY : {:?}", &pair); pair})
    }

    pub fn dp_alg_1_naive(mut self) -> (Vec<BDPair>, Vec<Edge>) {
        //         println!("----------------------------------------------------\nALGORITHM 1 NAIVE");
        let mut row_mask = vec![true; self.nof_rows()];
        let mut col_mask = vec![true; self.nof_cols()];

        let mut bd_pairs = Vec::<BDPair>::new();
        let mut edges = Vec::<Edge>::new();
        while let Some((s, t)) = self.frst_nonz_last_nonz_row(&row_mask, &col_mask) {
            let coeff: F = self.get(s, t).inv().unwrap_or_else(|| {
                panic!(
                    "M[{s}][{t}]={} is not invertible, matrix :\n {}",
                    self.get(s, t),
                    self
                )
            });
            // //             println!(
            //                 "entering the while loop, s : {s}, t : {t}, coeff : {coeff}, matrix :\n{}\nbd_pairs : {:?}",
            //                 self.to_masked_string(&row_mask, &col_mask),
            //                 bd_pairs
            //             );
            debug_assert_eq!(coeff * (*self.get(s, t)), F::one());

            for y in ((t + 1)..self.nof_cols())
                .filter(|&y| col_mask[y])
                .filter(|&y| *self.get(s, y) != F::zero())
                .collect::<Vec<_>>()
                .into_iter()
            // fuck you borrow checker, i will do it in a better way anyway xD
            {
                edges.push((t, y));

                self.add_col_mult(t, y, -(*self.get(s, y)) * coeff);
            }

            bd_pairs.push((s, t));
            row_mask[s] = false;
            col_mask[t] = false;
            //             println!("end while loop");
        }
        //         println!("bd_pairs last time : {:?}", bd_pairs);
        // //         println!(
        //             "matrix last time :\n{}",
        //             self.to_masked_string(&row_mask, &col_mask)
        //         );
        //         println!("END ALGORITHM 1 NAIVE\n----------------------------------------------------");
        (bd_pairs, edges)
    }

    pub fn dp_alg_2_naive(mut self) -> (Vec<BDPair>, Vec<Edge>) {
        // println!("----------------------------------------------------\nALGORITHM 2 NAIVE");
        let mut row_mask = vec![true; self.nof_rows()];
        let mut col_mask = vec![true; self.nof_cols()];

        let mut bd_pairs = Vec::<BDPair>::new();
        let mut edges = Vec::<Edge>::new();

        while let Some((s, t)) = self.last_nonz_frst_nonz_col(&row_mask, &col_mask) {
            // println!(
            //     "entering the while loop, s : {s}, t : {t}, matrix :\n{}\nbd_pairs : {:?}",
            //     self.to_masked_string(&row_mask, &col_mask),
            //     bd_pairs
            // );
            let coeff: F = self.get(s, t).inv().unwrap_or_else(|| {
                panic!(
                    "M[{s}][{t}]={} is not invertible, matrix :\n {}",
                    self.get(s, t),
                    self
                )
            });
            // debug_assert_eq!(coeff * (*self.get(s, t)), F::one());
            // println!("coeff : {coeff}");

            for x in (0..s)
                .rev()
                .filter(|&x| row_mask[x])
                .filter(|&x| *self.get(x, t) != F::zero())
                .collect::<Vec<_>>()
                .into_iter()
            // fuck you borrow checker, i will do it in a better way anyway xD
            {
                edges.push((s, x));

                self.add_row_mult(s, x, -(*self.get(x, t)) * coeff);
            }

            bd_pairs.push((s, t));
            row_mask[s] = false;
            col_mask[t] = false;
        }

        // println!("bd_pairs last time : {:?}", bd_pairs);
        // println!(
        //     "matrix last time :\n{}",
        //     self.to_masked_string(&row_mask, &col_mask)
        // );
        // println!("END ALGORITHM 2 NAIVE\n----------------------------------------------------");
        (bd_pairs, edges)
    }

    // OPTIMIZED VERSION
    pub fn dp_alg_2(mut self) -> (Vec<BDPair>, Vec<Edge>) {
        let mut bd_pairs = Vec::<BDPair>::new();
        let mut edges = Vec::<Edge>::new();

        let mut next_col = 0;
        let col_len = self.col_len();
        let nof_cols = self.nof_cols();
        let buf_len = self.buf.len();

        let mut stack = Vec::with_capacity(col_len);
        let zero = F::zero();
        let buf_ptr = self.buf.as_mut_ptr();
        let stack_ptr = stack.as_mut_ptr();

        while let Some(idx) = (next_col..buf_len).find(|&idx| unsafe { *buf_ptr.add(idx) != zero })
        {
            let t = idx / col_len;
            next_col = (t + 1) * col_len;
            (idx..next_col)
                .filter(|&idx_1| unsafe { *buf_ptr.add(idx_1) != zero })
                .for_each(|idx_1| stack.push(idx_1));

            let s_buf_idx = stack.len() - 1; // no overflow since at least idx is on the stack
            let s_buf = unsafe { *stack_ptr.add(s_buf_idx) };
            unsafe {
                stack.set_len(s_buf_idx);
            }
            let s = s_buf % col_len;
            let coeff: F = unsafe { -(*buf_ptr.add(s_buf)).inv_unchecked() };

            for &x_buf in stack.iter() {
                let x = x_buf % col_len;
                let coeff_x = unsafe { *buf_ptr.add(x_buf) } * coeff;
                edges.push((s, x));

                {
                    let mut s_ptr = unsafe { buf_ptr.add(s_buf) };
                    let mut x_ptr = unsafe { buf_ptr.add(x_buf) };
                    for _ in (t + 1)..nof_cols {
                        s_ptr = unsafe { s_ptr.add(col_len) };
                        x_ptr = unsafe { x_ptr.add(col_len) };
                        unsafe { *x_ptr += coeff_x * (*s_ptr) };
                    }
                }
            }

            {
                let mut s_ptr = unsafe { buf_ptr.add(s_buf) };
                for _ in (t + 1)..nof_cols {
                    s_ptr = unsafe { s_ptr.add(col_len) };
                    unsafe { *s_ptr = zero };
                }
            }

            bd_pairs.push((s, t));
            unsafe {
                stack.set_len(0);
            } // no pointers on the stack, so no memory leaks
        }
        (bd_pairs, edges)
    }

    pub fn dp_alg_1(&self) -> (Vec<BDPair>, Vec<Edge>) {
        let (m, n) = self.shape();
        let (mut bd_pair_t, mut edges_t) = self.poincare_transform().dp_alg_2();

        let mut temp;
        for (b, d) in &mut bd_pair_t {
            temp = n - 1 - *b;
            *b = m - 1 - *d;
            *d = temp
        }

        for (d, d_succ) in &mut edges_t {
            *d = n - 1 - *d;
            *d_succ = n - 1 - *d_succ;
        }

        (bd_pair_t, edges_t)
    }
}
