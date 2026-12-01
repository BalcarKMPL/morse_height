#[derive(Debug, Clone, Copy)]
pub struct ArrayIter<const N: usize> {
    limits: [u32; N],
    current: [u32; N],
    if_end: bool,
}

impl<const N: usize> ArrayIter<N> {
    pub fn new(limits: [u32; N]) -> Self {
        ArrayIter {
            limits,
            current: [0; N],
            if_end: false,
        }
    }
}

impl<const N: usize> Iterator for ArrayIter<N> {
    type Item = [u32; N];

    fn next(&mut self) -> Option<Self::Item> {
        if self.if_end {
            return None;
        }
        let to_return = self.current;

        for (v, lim) in &mut self.current.iter_mut().zip(self.limits) {
            *v += 1;
            if *v == lim {
                *v = 0;
            } else {
                return Some(to_return);
            }
        }

        self.if_end = true;
        Some(to_return)
    }
}

#[cfg(test)]
mod tests {
    use crate::helper_types::ArrayIter;
    fn digits_to_val<const N: usize>(digits: &[u32; N], bases: &[u32; N]) -> u32 {
        let mut sum = 0;
        for i in (0..N).rev() {
            sum *= bases[i];
            sum += digits[i];
        }
        sum
    }

    fn digit_test<const N: usize>(bases: [u32; N]) {
        let lim: u32 = bases.iter().product();
        let mut iter = ArrayIter::new(bases);
        for i in 0..lim {
            let val1 = i;
            let digits = iter.next().unwrap();
            let val2 = digits_to_val(&digits, &bases);
            if val1 != val2 {
// //                 println!(
//                     "{:?} in bases {:?} is equal to {}, and not to {}",
//                     digits, bases, val2, val1
//                 );
            }
        }
        assert!(iter.next().is_none());
    }

    #[test]
    fn test_1() {
        digit_test([1]);
    }

    #[test]
    fn test_11() {
        digit_test([1, 1]);
    }

    #[test]
    fn test_2() {
        digit_test([1, 1, 1, 1, 1, 1, 1, 1, 1, 1]);
    }

    #[test]
    fn test_3() {
        digit_test([2]);
    }

    #[test]
    fn test_4() {
        digit_test([10, 10]);
    }

    #[test]
    fn test_5() {
        digit_test([1, 12, 14, 19, 9, 4, 3, 7]);
    }
}
