use crate::algebra::{Matrix, field::Field};

mod matrix_dunce_hat;
mod matrix_dunce_hat_squared;
mod geometric_dunce_hat;

pub use matrix_dunce_hat::matrix_dunce_hat;
pub use matrix_dunce_hat_squared::matrix_dunce_hat_squared;
pub use geometric_dunce_hat::geometric_dunce_hat;

// returns M x N matrix
fn matrix_from_01_matrix<const N: usize, const M: usize, F: Field>(tab: [[i8; N]; M]) -> Matrix<F> {
    let mut m = Matrix::zero(M, N);
    let zero = F::zero();
    let one = F::one();

    for i in 0..M {
        for j in 0..N {
            *m.get_mut(i, j) = match tab[i][j] {
                0 => zero,
                1 => one,
                -1 => -one,
                _ => unreachable!()
            };
        }
    }

    m
}