use crate::{algebra::field::Field, complex::Complex, examples::matrix_from_01_matrix, helper_types::IndexedChar};

pub fn matrix_dunce_hat_squared<F: Field>() -> Complex<IndexedChar, F> {
    let m_array = [
        [1,1,1,   1,1,1,   1,1,1],  // A
        [1,1,0,   1,1,0,   1,1,0],  // B
        [0,1,1,   0,1,1,   0,1,1],  // B

        [1,1,1,   1,1,1,   0,0,0],  // C
        [1,1,0,   1,1,0,   0,0,0],  // D
        [0,1,1,   0,1,1,   0,0,0],  // D

        [0,0,0,   1,1,1,   1,1,1],  // C
        [0,0,0,   1,1,0,   1,1,0],  // D
        [0,0,0,   0,1,1,   0,1,1],  // D
    ];

    Complex::bidimensional_complex(matrix_from_01_matrix::<_, _, F>(m_array))
}