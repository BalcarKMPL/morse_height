use std::str::FromStr;

use crate::{algebra::field::Field, complex::{CellLabel, Complex, ComplexBuilder}, examples::matrix_from_01_matrix, helper_types::{IndexedChar, ShortStr}};

pub fn matrix_dunce_hat_squared<F: Field>() -> Complex<ShortStr<3>, F> {
    let m_array = [
        [1,1,1,   1,1,1,   1,1,1], 
        [1,1,0,   1,1,0,   1,1,0], 
        [0,1,1,   0,1,1,   0,1,1], 

        [1,1,1,   1,1,1,   0,0,0], 
        [1,1,0,   1,1,0,   0,0,0], 
        [0,1,1,   0,1,1,   0,0,0], 

        [0,0,0,   1,1,1,   1,1,1], 
        [0,0,0,   1,1,0,   1,1,0], 
        [0,0,0,   0,1,1,   0,1,1], 
    ];

    let vertex = (0, ShortStr::from_str("v").unwrap()).into();
    let faces: Vec<CellLabel<ShortStr<3>>> = (0..9).map(|j| (1, ShortStr::new(&format!("e{}", j + 1))).into()).collect();
    let cofaces: Vec<CellLabel<ShortStr<3>>> = (0..9).map(|i| (2, ShortStr::new(&format!("l{}", i + 1))).into()).collect();

    let one = F::one();
    let mut builder = ComplexBuilder::new();
    builder.push_cell(vertex);

    for i in 0..9 {
        for j in 0..9 {
            if m_array[i][j] == 1 {
                builder.push_boundary(
                    cofaces[j], 
                    faces[i], 
                    one 
                );
            }
        }
    }

    builder.try_into().unwrap()
}