use crate::{algebra::field::Field, complex::Complex, examples::matrix_from_01_matrix, helper_types::IndexedChar};

pub fn matrix_dunce_hat<F: Field>() -> Complex<IndexedChar, F> {
    let m_array = [
        [1,1,1],
        [1,1,0],
        [0,1,1],
    ];

    Complex::bidimensional_complex(
        matrix_from_01_matrix::<_, _, F>(
            m_array
        )
    )
}