// #![allow(dead_code)]
// #![allow(unused_imports)]

use crate::{algebra::Z, complex::Searcher, examples::{geometric_dunce_hat, matrix_dunce_hat, matrix_dunce_hat_squared}};

mod algebra;
mod helper_types;
mod complex;
mod examples;

type F = Z<2>;

fn main() {
    let complex_name = match std::env::args().skip(1).next() {
        Some(s) => s,
        None => {
            println!("Give the name of the complex or its number, e.g.:");
            println!("cargo r --release matrix_dunce_hat");
            println!("cargo r --release 0");
            return;
        },
    };
    
    if complex_name == "matrix_dunce_hat" || complex_name == "0" {
        let complex = matrix_dunce_hat::<F>();
        println!("Working on Matrix Dunce Hat with coupled form algorithm (ETA: 1 s)");
        let (height_couples, filter_couples, filters_count_couples, duration_couples) = Searcher::new_coupled_exhaustive(&complex, 0);
        println!("Working on Matrix Dunce Hat with dimension separated form algorithm (ETA: 1 s)");
        let (height_dimsep, filter_dimsep, filters_count_dimsep, duration_dimsep) = Searcher::dimsep_exhaustive(&complex, 0);
        
        println!("Matrix Dunce Hat");
        assert_eq!(height_couples, height_dimsep);
        println!("Morse height = {}", height_couples);
        println!("");
        println!("         Coupled form time: {} s", duration_couples.as_secs());
        println!("Dimension sorted form time: {} s", duration_dimsep.as_secs());
        println!("");
        println!("         Coupled form filter count: {}", filters_count_couples);
        println!("Dimension sorted form filter count: {}", filters_count_dimsep);
    }
    
    if complex_name == "geometric_dunce_hat" || complex_name == "1" {
        let complex = geometric_dunce_hat::<F>();
        println!("Working on Geometric Dunce Hat with coupled form algorithm (ETA: 80 s)");
        let (height_couples, filter_couples, filters_count_couples, duration_couples) = Searcher::new_coupled_exhaustive(&complex, 0);
        println!("Working on Geometric Dunce Hat with dimension separated form algorithm (ETA: 9 min)");
        let (height_dimsep, filter_dimsep, filters_count_dimsep, duration_dimsep) = Searcher::dimsep_exhaustive(&complex, 0);
        
        println!("Geometric Dunce Hat");
        assert_eq!(height_couples, height_dimsep);
        println!("Morse height = {}", height_couples);
        println!("");
        println!("         Coupled form time: {} s", duration_couples.as_secs());
        println!("Dimension sorted form time: {} s", duration_dimsep.as_secs());
        println!("");
        println!("         Coupled form filter count: {}", filters_count_couples);
        println!("Dimension sorted form filter count: {}", filters_count_dimsep);
    }
    
    if complex_name == "matrix_dunce_hat_squared" || complex_name == "2" {
        let complex = matrix_dunce_hat_squared::<F>();
        println!("Working on Matrix Dunce Hat Kronecker Squared with coupled form algorithm (ETA: 97 h)");
        let (height_couples, filter_couples, filters_count_couples, duration_couples) = Searcher::new_coupled_exhaustive(&complex, 0);
        println!("Working on Matrix Dunce Hat Kronecker Squared with dimension separated form algorithm (ETA: 123 h)");
        let (height_dimsep, filter_dimsep, filters_count_dimsep, duration_dimsep) = Searcher::dimsep_exhaustive(&complex, 0);
        
        println!("Matrix Dunce Hat Kronecker Squared");
        assert_eq!(height_couples, height_dimsep);
        println!("Morse height = {}", height_couples);
        println!("");
        println!("         Coupled form time: {} s", duration_couples.as_secs());
        println!("Dimension sorted form time: {} s", duration_dimsep.as_secs());
        println!("");
        println!("         Coupled form filter count: {}", filters_count_couples);
        println!("Dimension sorted form filter count: {}", filters_count_dimsep);
    }
}
