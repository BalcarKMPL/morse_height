use std::fmt::{Debug, Display};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

pub type Int = u16;

pub trait Field:
    Sized
    + From<i32>
    + From<Int>
    + Into<Int>
    + Debug
    + Display
    + Eq
    + Copy
    + Neg<Output = Self>
    + Add<Self, Output = Self>
    + AddAssign
    + Mul<Self, Output = Self>
    + MulAssign
    + Sub<Self, Output = Self>
    + SubAssign
    + Div<Self, Output = Self>
    + DivAssign + Send + Sync
{
    const ASSERT: Int;   // this variable is to perform some kind of asserts at compile time,
                        // see Z<N> implementation of this const
    fn zero() -> Self;
    fn one() -> Self;
    fn is_zero(&self) -> bool {
        self == &Self::zero()
    }
    fn inv(self) -> Option<Self> {
        (!self.is_zero()).then_some(self.inv_unchecked())
    }
    fn inv_unchecked(self) -> Self;
}
