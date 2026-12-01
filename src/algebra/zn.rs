use super::field::{Field, Int};
use std::{
    fmt,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Z<const N: Int> {
    val: Int,
}

impl<const N: Int> Z<N> {
    const fn modulus() -> Int {
        N
    }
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
        if N % i == 0 {
            return false;
        }
        i += 1;
    }
    true
}

#[cfg(test)]
mod test {
    use super::*;
    type F = Z<97>;

    #[test]
    fn zn_add_test() {
        let modulus = F::modulus();

        for i in 0..(2 * modulus) {
            for j in 0..(2 * modulus) {
                let a: F = i.into();
                let b: F = j.into();
                let v1 = a + b;
                let v2: F = (i + j).into();
                // println!("{} != {}", v1, v2);
                assert_eq!(v1, v2);
            }
        }
    }

    #[test]
    fn zn_sub_test() {
        let modulus = F::modulus();

        for i in 0..(2 * modulus) {
            for j in 0..(2 * modulus) {
                let a: F = i.into();
                let b: F = j.into();
                let v1 = a - b;
                let v2: F = ((((((i as i128) - (j as i128)) % (modulus as i128))
                    + (modulus as i128))
                    % (modulus as i128)) as Int)
                    .into();
                // println!("{} != {}", v1, v2);
                assert_eq!(v1, v2);
            }
        }
    }

    #[test]
    fn zn_mul_test() {
        let modulus = F::modulus();

        for i in 0..(2 * modulus) {
            for j in 0..(2 * modulus) {
                let a: F = i.into();
                let b: F = j.into();
                let v1 = a * b;
                let v2: F = ((((i as u128) * (j as u128)) % (modulus as u128)) as Int).into();
                // println!("{} != {}", v1, v2);
                assert_eq!(v1, v2);
            }
        }
    }

    #[test]
    fn zn_inv_test() {
        let modulus = F::modulus();

        for i in 1..modulus {
            let val = F::from(i);
            let inverted: Int = val.inv().unwrap().into();
            // println!("inv({})={}", val, inverted);
            assert_eq!((((inverted as u128) * (i as u128)) % (modulus as u128)), 1);
        }
    }

    #[test]
    fn from_i32() {
        type F = Z<7>;
        assert_eq!(F::from(0).val, 0);
        assert_eq!(F::from(-1).val, 6);
        assert_eq!(F::from(13).val, 6);
    }

    #[test]
    fn quick_test() {
        let x: Z<3> = 2.into();
        let xinv = x.inv().unwrap();
        assert_eq!(x * xinv, Z::one());
    }

    #[test]
    fn prime_detecting_test() {
        assert_eq!(is_prime::<2>(), true);
        assert_eq!(is_prime::<3>(), true);
        assert_eq!(is_prime::<4>(), false);
        assert_eq!(is_prime::<5>(), true);
        assert_eq!(is_prime::<6>(), false);
        assert_eq!(is_prime::<7>(), true);
        assert_eq!(is_prime::<8>(), false);
        assert_eq!(is_prime::<9>(), false);
        assert_eq!(is_prime::<10>(), false);
        assert_eq!(is_prime::<11>(), true);
        assert_eq!(is_prime::<12>(), false);
        assert_eq!(is_prime::<13>(), true);
        assert_eq!(is_prime::<14>(), false);
        assert_eq!(is_prime::<15>(), false);
        assert_eq!(is_prime::<16>(), false);
        assert_eq!(is_prime::<17>(), true);
        assert_eq!(is_prime::<18>(), false);
        assert_eq!(is_prime::<19>(), true);
        assert_eq!(is_prime::<20>(), false);
        assert_eq!(is_prime::<21>(), false);
        assert_eq!(is_prime::<22>(), false);
        assert_eq!(is_prime::<23>(), true);
        assert_eq!(is_prime::<24>(), false);
        assert_eq!(is_prime::<25>(), false);
        assert_eq!(is_prime::<26>(), false);
        assert_eq!(is_prime::<27>(), false);
        assert_eq!(is_prime::<28>(), false);
        assert_eq!(is_prime::<29>(), true);
        assert_eq!(is_prime::<30>(), false);
        assert_eq!(is_prime::<31>(), true);
        assert_eq!(is_prime::<32>(), false);
        assert_eq!(is_prime::<33>(), false);
        assert_eq!(is_prime::<34>(), false);
        assert_eq!(is_prime::<35>(), false);
        assert_eq!(is_prime::<36>(), false);
        assert_eq!(is_prime::<37>(), true);
        assert_eq!(is_prime::<38>(), false);
        assert_eq!(is_prime::<39>(), false);
        assert_eq!(is_prime::<40>(), false);
        assert_eq!(is_prime::<41>(), true);
        assert_eq!(is_prime::<42>(), false);
        assert_eq!(is_prime::<43>(), true);
        assert_eq!(is_prime::<44>(), false);
        assert_eq!(is_prime::<45>(), false);
        assert_eq!(is_prime::<46>(), false);
        assert_eq!(is_prime::<47>(), true);
        assert_eq!(is_prime::<48>(), false);
        assert_eq!(is_prime::<49>(), false);
        assert_eq!(is_prime::<50>(), false);
        assert_eq!(is_prime::<51>(), false);
        assert_eq!(is_prime::<52>(), false);
        assert_eq!(is_prime::<53>(), true);
        assert_eq!(is_prime::<54>(), false);
        assert_eq!(is_prime::<55>(), false);
        assert_eq!(is_prime::<56>(), false);
        assert_eq!(is_prime::<57>(), false);
        assert_eq!(is_prime::<58>(), false);
        assert_eq!(is_prime::<59>(), true);
        assert_eq!(is_prime::<60>(), false);
        assert_eq!(is_prime::<61>(), true);
        assert_eq!(is_prime::<62>(), false);
        assert_eq!(is_prime::<63>(), false);
        assert_eq!(is_prime::<64>(), false);
        assert_eq!(is_prime::<65>(), false);
        assert_eq!(is_prime::<66>(), false);
        assert_eq!(is_prime::<67>(), true);
        assert_eq!(is_prime::<68>(), false);
        assert_eq!(is_prime::<69>(), false);
        assert_eq!(is_prime::<70>(), false);
        assert_eq!(is_prime::<71>(), true);
        assert_eq!(is_prime::<72>(), false);
        assert_eq!(is_prime::<73>(), true);
        assert_eq!(is_prime::<74>(), false);
        assert_eq!(is_prime::<75>(), false);
        assert_eq!(is_prime::<76>(), false);
        assert_eq!(is_prime::<77>(), false);
        assert_eq!(is_prime::<78>(), false);
        assert_eq!(is_prime::<79>(), true);
        assert_eq!(is_prime::<80>(), false);
        assert_eq!(is_prime::<81>(), false);
        assert_eq!(is_prime::<82>(), false);
        assert_eq!(is_prime::<83>(), true);
        assert_eq!(is_prime::<84>(), false);
        assert_eq!(is_prime::<85>(), false);
        assert_eq!(is_prime::<86>(), false);
        assert_eq!(is_prime::<87>(), false);
        assert_eq!(is_prime::<88>(), false);
        assert_eq!(is_prime::<89>(), true);
        assert_eq!(is_prime::<90>(), false);
        assert_eq!(is_prime::<91>(), false);
        assert_eq!(is_prime::<92>(), false);
        assert_eq!(is_prime::<93>(), false);
        assert_eq!(is_prime::<94>(), false);
        assert_eq!(is_prime::<95>(), false);
        assert_eq!(is_prime::<96>(), false);
        assert_eq!(is_prime::<97>(), true);
        assert_eq!(is_prime::<98>(), false);
        assert_eq!(is_prime::<99>(), false);
        assert_eq!(is_prime::<100>(), false);
    }

}