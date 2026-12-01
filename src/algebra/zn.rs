use super::field::{Field, Int};
use std::{
    fmt,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Z<const N: Int> {
    val: Int,
}

impl<const N: Int> From<Z<N>> for usize {
    fn from(x: Z<N>) -> Self {
        x.val as usize
    }
}

impl<const N: Int> From<Z<N>> for Int {
    fn from(x: Z<N>) -> Self {
        let _ = Z::<N>::ASSERT;
        x.val
    }
}

impl<const N: Int> From<i32> for Z<N> {
    fn from(mut x: i32) -> Self {
        let _ = Self::ASSERT;
        x %= N as i32;
        if x < 0 {
            x += N as i32;
        }
        Self {
            val: x as Int
        }
    }
}

impl<const N: Int> From<Int> for Z<N> {
    fn from(val: Int) -> Self {
        let _ = Self::ASSERT;
        Self { val: val % N }
    }
}

impl From<Z<2>> for bool {
	fn from(val : Z<2>) -> Self {
		val != Z::<2>::zero()
	}
}

impl From<bool> for Z<2> {
	fn from(val : bool) -> Self {
		Self { val : val as Int }
	}
}

impl<const N: Int> Add for Z<N> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            val: (self.val + rhs.val) % N,
        }
    }
}

impl<const N: Int> AddAssign for Z<N> {
    fn add_assign(&mut self, rhs: Self) {
        self.val = (self.val + rhs.val) % N;
    }
}

impl<const N: Int> Neg for Z<N> {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            val: (N - self.val),
        }
    }
}

impl<const N: Int> Mul for Z<N> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            val: (self.val * rhs.val) % N,
        }
    }
}

impl<const N: Int> MulAssign for Z<N> {
    fn mul_assign(&mut self, rhs: Self) {
        self.val = (self.val * rhs.val) % N;
    }
}

impl<const N: Int> Sub for Z<N> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            val: (self.val + N - rhs.val) % N,
        }
    }
}

impl<const N: Int> SubAssign for Z<N> {
    fn sub_assign(&mut self, rhs: Self) {
        self.val = (self.val + N - rhs.val) % N;
    }
}

impl<const N: Int> Div for Z<N> {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        self * rhs.inv().expect("division by zero")
    }
}

impl<const N: Int> DivAssign for Z<N> {
    fn div_assign(&mut self, rhs: Self) {
        *self *= rhs.inv().expect("division by zero")
    }
}

impl<const N: Int> fmt::Debug for Z<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.val)
    }
}

impl<const N: Int> fmt::Display for Z<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.val)
    }
}

impl<const N: Int> Field for Z<N> {
    fn zero() -> Self {
        let _ = Self::ASSERT;
        Self { val: 0 }
    }

    fn one() -> Self {
        let _ = Self::ASSERT;
        Self { val: 1 }
    }

    const ASSERT: Int = {
        // THIS ASSERTIONS ARE OPTIMISED AWAY :<<<
        // I DONT KNOW HOW TO FIX IT
        let is_modulus_big_enough = N >= 2;
        let o_modulus_squared = N.checked_mul(N);
        let is_modulus_small_enough = o_modulus_squared.is_some();
        let is_modulus_prime = is_prime::<N>();

        assert!(is_modulus_big_enough, "modulus is too small");
        assert!(is_modulus_small_enough, "modulus is too big");
        assert!(is_modulus_prime, "modulus is not prime");

        o_modulus_squared.unwrap()
    };

    fn inv_unchecked(self) -> Self {
        if self.val <= 1 {
            return self;
        }
        if self.val == N - 1 {
            return self;
        }
        for i in 2..N {
            if (self.val * i) % N == 1 {
                return Self { val: i };
            }
        }
        panic!("AAAAAAAAA DIDN'T FIND INVERSE OF {} IN Z_{}", self, N);
    }
}

const fn is_prime<const N: Int>() -> bool {
    let mut i = 2;
    while i < N {
        if N.is_multiple_of(i) {
            return false;
        }
        i += 1;
    }
    true
}
