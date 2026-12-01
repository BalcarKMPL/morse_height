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
