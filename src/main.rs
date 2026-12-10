#![deny(dead_code)]

use crate::{algebra::{Z, field::Field}, complex::{Complex, FilteredComplex, PartialFilter, Searcher}, examples::{geometric_dunce_hat, matrix_dunce_hat, matrix_dunce_hat_squared, krzemuch}, helper_types::Etiquette};

mod algebra;
mod helper_types;
mod complex;
mod examples;

const DETAILED_PRINT: bool = false;
type F = Z<2>;

#[macro_export]
macro_rules! detailed_println {
    ($($arg:tt)*) => {
        if crate::DETAILED_PRINT {
            std::println!($($arg)*);
        }
    };
}


fn main() {
    let (complex_name, mode) = {
        let args = std::env::args().collect::<Vec<_>>();
        let complex_names = ["matrix_dunce_hat", "geometric_dunce_hat", "matrix_dunce_hat_squared", "krzemuch"];
        let modes = ["coupled", "dimsort", "both", "verify"];
        if args.len() < 3 { 
            print_tutorial(); 
            return;
        }
        if !complex_names.contains(&args[1].as_str()) {
            println!("Entered invalid complex name.");
            println!("Valid names: matrix_dunce_hat, geometric_dunce_hat, matrix_dunce_hat_squared");
            println!("Name entered: {}", args[1].as_str());
            println!("For full tutorial, run");
            println!("cargo r --release");
            return;
        }
        if !modes.contains(&args[2].as_str()) {
            println!("Entered invalid mode.");
            println!("Valid modes: coupled, dimsort, both, verify");
            println!("Name entered: {}", args[2].as_str());
            println!("For full tutorial, run");
            println!("cargo r --release");
            return;
        }
        (args[1].clone(), args[2].clone())
    };
    
    if complex_name == "matrix_dunce_hat" {
        let complex = matrix_dunce_hat::<F>();
        if mode == "coupled" {
            coupled_alg("Matrix Dunce Hat", "1 s", complex);
        } else if mode == "dimsort" {
            dimsort_alg("Matrix Dunce Hat", "1 s", complex);
        } else if mode == "both" {
            both_algs("Matrix Dunce Hat", "1 s", "1 s", complex);
        } else if mode == "verify" {
            matrix_dunce_hat_verify::<F>();
        } else {
            unreachable!()
        }
    }

    if complex_name == "krzemuch" {
        let complex = krzemuch::<F>();
        if mode == "coupled" {
            coupled_alg("Matrix Dunce Hat", "1 s", complex);
        } else if mode == "dimsort" {
            dimsort_alg("Matrix Dunce Hat", "1 s", complex);
        } else if mode == "both" {
            both_algs("Matrix Dunce Hat", "1 s", "1 s", complex);
        } else if mode == "verify" {
            unreachable!()
        } else {
            unreachable!()
        }
    }
    
    if complex_name == "geometric_dunce_hat" {
        let complex = geometric_dunce_hat::<F>();
        if mode == "coupled" {
            coupled_alg("Geometric Dunce Hat", "80 s", complex);
        } else if mode == "dimsort" {
            dimsort_alg("Geometric Dunce Hat", "9 min", complex);
        } else if mode == "both" {
            both_algs("Geometric Dunce Hat", "80 s", "9 min", complex);
        } else if mode == "verify" {
            geometric_dunce_hat_verify::<F>();
        } else {
            unreachable!()
        }
    }
    
    if complex_name == "matrix_dunce_hat_squared" {
        let complex = matrix_dunce_hat_squared::<F>();
        if mode == "coupled" {
            coupled_alg("Matrix Dunce Hat Squared", "97 h", complex);
        } else if mode == "dimsort" {
            dimsort_alg("Matrix Dunce Hat Squared", "123 h", complex);
        } else if mode == "both" {
            both_algs("Matrix Dunce Hat Squared", "97 h", "123 h", complex);
        } else if mode == "verify" {
            matrix_dunce_hat_squared_verify::<F>();
        } else {
            unreachable!()
        }
    }
}

fn coupled_alg<E: Etiquette, F: Field>(name: &str, time: &str, complex: Complex<E, F>) {
    println!("Working on {name} with coupled form algorithm (ETA: {time})");
    let (height, filter, filters_count, duration) = Searcher::new_coupled_exhaustive(&complex);

    println!();
    println!("Minimal filter found: {}", filter);
    println!();
    println!("Morse height of {} = {}", name, height);
    println!();
    println!("Coupled form time: {} s", duration.as_secs());
    println!();
    println!("Coupled form filter count: {}", filters_count);
}

fn dimsort_alg<E: Etiquette, F: Field>(name: &str, time: &str, complex: Complex<E, F>) {
    println!("Working on {name} with dimension sorted form algorithm (ETA: {time})");
    let (height, filter, filters_count, duration) = Searcher::dimsort_exhaustive(&complex);

    println!();
    println!("Minimal filter found: {}", filter);
    println!();
    println!("Morse height of {} = {}", name, height);
    println!();
    println!("Dimension sorted form time: {} s", duration.as_secs());
    println!();
    println!("Dimension sorted form filter count: {}", filters_count);
}

fn both_algs<E: Etiquette, F: Field>(name: &str, time_coupled: &str, time_dimsort: &str, complex: Complex<E, F>) {
    println!("Working on {name} with coupled form algorithm (ETA: {time_coupled})");
    let (height_coupled, filter_coupled, filters_count_coupled, duration_coupled) = Searcher::new_coupled_exhaustive(&complex);
    println!("Working on {name} with dimension sorted form algorithm (ETA: {time_dimsort})");
    let (height_dimsort, filter_dimsort, filters_count_dimsort, duration_dimsort) = Searcher::dimsort_exhaustive(&complex);
    
    println!();
    println!("Minimal eager coupled filter found: {}", filter_coupled);
    println!();
    println!("Minimal dimension sorder filter found: {}", filter_dimsort);
    assert_eq!(height_coupled, height_dimsort);
    println!("Morse height of {} = {}", name, height_coupled);
    println!();
    println!("                 Coupled form time: {} s", duration_coupled.as_secs());
    println!("        Dimension sorted form time: {} s", duration_dimsort.as_secs());
    println!();
    println!("         Coupled form filter count: {}", filters_count_coupled);
    println!("Dimension sorted form filter count: {}", filters_count_dimsort);
}

fn print_tutorial() {
    println!("Give the name of the complex and the mode of the algorithm, e.g.:");
    println!();
    println!("cargo r --release name mode");
    println!();
    println!("Where name is one of:");
    println!("\t- matrix_dunce_hat");
    println!("\t- geometric_dunce_hat");
    println!("\t- matrix_dunce_hat_squared");
    println!();
    println!("And mode is one of:");
    println!("\t- coupled - for algorithm visiting only eager coupled form filters");
    println!("\t- dimsort - for algorithm visiting all filters with cells sorted by dimension");
    println!("\t- both    - for running both algorithm");
}

fn matrix_dunce_hat_verify<F: Field>() {
    let complex = matrix_dunce_hat::<F>();
    let mut pf = PartialFilter::new(&complex);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    let fc = FilteredComplex::try_from(pf).expect("All cells should be in place");

    println!("Partial filter of height = {}:\n{}", fc.height(), fc);
}

fn geometric_dunce_hat_verify<F: Field>() {
    let complex = geometric_dunce_hat::<F>();
    let mut pf = PartialFilter::new(&complex);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(2);
    pf.push_crit(1);
    pf.push_crit(1);
    pf.push_crit(1);
    pf.push_crit(8);
    pf.push_crit(7);
    pf.push_crit(6);
    pf.push_crit(3);
    pf.push_crit(4);
    pf.push_crit(2);
    pf.push_crit(0);
    pf.push_crit(2);
    pf.push_crit(0);
    pf.push_crit(1);
    pf.push_crit(0);
    let fc = FilteredComplex::try_from(pf).expect("All cells should be in place");

    println!("Partial filter of height = {}:\n{}", fc.height(), fc);
}

fn matrix_dunce_hat_squared_verify<F: Field>() {
    let complex = matrix_dunce_hat_squared::<F>();
    let mut pf = PartialFilter::new(&complex);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    pf.push_crit(0);
    let fc = FilteredComplex::try_from(pf).expect("All cells should be in place");

    println!("Partial filter of height = {}:\n{}", fc.height(), fc);
}
