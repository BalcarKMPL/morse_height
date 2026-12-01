use crate::{algebra::{Z, field::Field}, complex::{Complex, Searcher}, examples::{geometric_dunce_hat, matrix_dunce_hat, matrix_dunce_hat_squared}, helper_types::Etiquette};

mod algebra;
mod helper_types;
mod complex;
mod examples;

type F = Z<2>;

fn main() {
    let (complex_name, mode) = {
        let args = std::env::args().collect::<Vec<_>>();
        let complex_names = ["matrix_dunce_hat", "geometric_dunce_hat", "matrix_dunce_hat_squared"];
        let modes = ["coupled", "dimsort", "both"];
        if args.len() < 3 { 
            print_tutorial(); 
            return;
        }
        if !complex_names.contains(&args[1].as_str()) {
            println!("Entered invalid complex name.");
            println!("Valid names: matrix_dunce_hat, geometric_dunce_hat, matrix_dunce_hat_squared");
            println!("Name entered: {}", &args[1].as_str());
            println!("For full tutorial, run");
            println!("cargo r --release");
            return;
        }
        if !modes.contains(&args[2].as_str()) {
            println!("Entered invalid mode.");
            println!("Valid modes: coupled, dimsort, both");
            println!("Name entered: {}", &args[2].as_str());
            println!("For full tutorial, run");
            println!("cargo r --release");
            return;
        }
        (args[1].clone(), args[2].clone())
    };
    
    if complex_name == "matrix_dunce_hat" {
        let complex = matrix_dunce_hat::<F>();
        if mode == "coupled" {
            coupled_alg("Matrix Dunce Hat Squared", "1 s", complex);
        }
        else if mode == "dimsort" {
            dimsort_alg("Matrix Dunce Hat Squared", "1 s", complex);
        }
        else if mode == "both" {
            both_algs("Matrix Dunce Hat Squared", "1 s", "1 s", complex);
        }
        else {
            unreachable!()
        }
    }
    
    if complex_name == "geometric_dunce_hat" {
        let complex = geometric_dunce_hat::<F>();
        if mode == "coupled" {
            coupled_alg("Geometric Dunce Hat", "80 s", complex);
        }
        else if mode == "dimsort" {
            dimsort_alg("Geometric Dunce Hat", "9 min", complex);
        }
        else if mode == "both" {
            both_algs("Geometric Dunce Hat", "80 s", "9 min", complex);
        }
        else {
            unreachable!()
        }
    }
    
    if complex_name == "matrix_dunce_hat_squared" {
        let complex = matrix_dunce_hat_squared::<F>();
        if mode == "coupled" {
            coupled_alg("Matrix Dunce Hat Squared", "97 h", complex);
        }
        else if mode == "dimsort" {
            dimsort_alg("Matrix Dunce Hat Squared", "123 h", complex);
        }
        else if mode == "both" {
            both_algs("Matrix Dunce Hat Squared", "97 h", "123 h", complex);
        }
        else {
            unreachable!()
        }
    }
}

fn coupled_alg<E: Etiquette, F: Field>(name: &str, time: &str, complex: Complex<E, F>) {
    println!("Working on {name} with coupled form algorithm (ETA: {time})");
    let (height, _, filters_count, duration) = Searcher::new_coupled_exhaustive(&complex, 0);

    println!("{name}");
    println!("Morse height = {}", height);
    println!("");
    println!("Coupled form time: {} s", duration.as_secs());
    println!("");
    println!("Coupled form filter count: {}", filters_count);
}

fn dimsort_alg<E: Etiquette, F: Field>(name: &str, time: &str, complex: Complex<E, F>) {
    println!("Working on {name} with dimension sorted form algorithm (ETA: {time})");
    let (height, _, filters_count, duration) = Searcher::dimsep_exhaustive(&complex, 0);

    println!("{name}");
    println!("Morse height = {}", height);
    println!("");
    println!("Dimension sorted form time: {} s", duration.as_secs());
    println!("");
    println!("Dimension sorted form filter count: {}", filters_count);
}

fn both_algs<E: Etiquette, F: Field>(name: &str, time_coupled: &str, time_dimsort: &str, complex: Complex<E, F>) {
    println!("Working on {name} with coupled form algorithm (ETA: {time_coupled})");
    let (height_couples, _filter_couples, filters_count_couples, duration_couples) = Searcher::new_coupled_exhaustive(&complex, 0);
    println!("Working on {name} with dimension separated form algorithm (ETA: {time_dimsort})");
    let (height_dimsep, _filter_dimsep, filters_count_dimsep, duration_dimsep) = Searcher::dimsep_exhaustive(&complex, 0);
    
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

fn print_tutorial() {
    println!("Give the name of the complex and the mode of the algorithm, e.g.:");
    println!();
    println!("cargo r --release name mode");
    println!();
    println!("Where name is one of:");
    println!("\t- matrix_dunce_hat");
    println!("\t- geometric_dunce_hat");
    println!("\t- matrix_dunce_hat_squared");
    println!("");
    println!("And mode is one of:");
    println!("\t- coupled - for algorithm visiting only eager coupled form filters");
    println!("\t- dimsort - for algorithm visiting all filters with cells sorted by dimension");
    println!("\t- both    - for running both algorithm");
}