use crate::algebra::{Matrix, field::Field};

mod matrix_dunce_hat;
mod matrix_dunce_hat_squared;
mod geometric_dunce_hat;

pub use matrix_dunce_hat::matrix_dunce_hat;
pub use matrix_dunce_hat_squared::matrix_dunce_hat_squared;
pub use geometric_dunce_hat::geometric_dunce_hat;
