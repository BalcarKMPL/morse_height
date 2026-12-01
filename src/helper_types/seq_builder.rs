use std::fmt::Debug;

/// This struct emulates building a sequence (self.second()) 
/// with elements of a set (self.first()) one by one.
#[derive(Clone)]
pub struct SequenceBuilder<T> {
    buf: Box<[T]>,
    split: usize,
}

impl<T> SequenceBuilder<T> {
    pub fn new(buf: Box<[T]>) -> Self {
        SequenceBuilder { buf, split: 0 }
    }

    pub fn len(&self) -> usize {
        self.sequence().len()
    }

    pub fn is_full(&self) -> bool {
        self.remaining().is_empty()
    }

    pub fn remaining(&self) -> &[T] {
        &self.buf[self.split..]
    }

    pub fn sequence(&self) -> &[T] {
        &self.buf[..self.split]
    }

    pub fn get_buffer(self) -> Box<[T]> {
        self.buf
    }
}

impl<T: Debug> Debug for SequenceBuilder<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "\nInserted: {:?}\nRemaining: {:?}", self.sequence(), self.remaining())
    }
}

impl<T: Debug> SequenceBuilder<T> {
    pub fn push(&mut self, index: usize) {
        assert!(index < self.remaining().len(), "SequenceBuilder tried to push element with index = {}. {:?}", index, &self);
        self.buf.swap(self.split, self.split + index);
        self.split += 1;
    }

    pub fn swap_in_sequence(&mut self, i1: usize, i2: usize) {
        assert!(i1 < self.sequence().len(), "Tried to swap two indicies, but the first one was in remaining elements.\ni1 = {i1}, i2 = {i2}. {:?}", &self);
        assert!(i1 < self.sequence().len(), "Tried to swap two indicies, but the first one was in remaining elements.\ni1 = {i1}, i2 = {i2}. {:?}", &self);
        self.buf.swap(i1, i2);
    }
}

impl<T: Eq> SequenceBuilder<T> {
    pub fn find_idx_of_remaining(&self, key: &T) -> Option<usize> {
        self.remaining().iter().position(|v| v.eq(key))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn seqs(len: usize) -> SequenceBuilder<usize> {
        SequenceBuilder::new((0..len).collect())
    }

    #[test]
    fn empty_sequence_test() {
        let s = seqs(5);
        assert_eq!(s.remaining(), &[0, 1, 2, 3, 4]);
        assert!(s.sequence().is_empty());
    }

    #[test]
    fn both_empty_test() {
        let s: SequenceBuilder<usize> = SequenceBuilder::new(Vec::new().into_boxed_slice());
        assert!(s.remaining().is_empty());
        assert!(s.sequence().is_empty());
    }

    #[test]
    fn push_with_swap_test() {
        let mut s = seqs(5);
        s.push(2);
        assert_eq!(s.sequence(), &[2]);
        assert_eq!(s.remaining(), &[1, 0, 3, 4]);
    }

    #[test]
    fn many_pushes_test() {
        let mut s = seqs(5);
        //   0 1 2 3 4 
        s.push(2); 
        // 2   1 0 3 4 
        s.push(0); 
        // 2 1   0 3 4 
        s.push(2); 
        // 2 1 4   3 0 
        assert_eq!(s.sequence(), &[2, 1, 4]);
        assert_eq!(s.remaining(), &[3, 0]);
    }

    #[test]
    fn push_without_swap_test() {
        let mut s = seqs(4);
        s.push(0);
        assert_eq!(s.sequence(), &[0]);
        assert_eq!(s.remaining(), &[1, 2, 3]);
    }

    #[test]
    fn push_last_test() {
        let mut s = seqs(4);
        s.push(3);
        assert_eq!(s.sequence(), &[3]);
        assert_eq!(s.remaining(), &[1, 2, 0]);
    }

    #[test]
    #[should_panic]
    fn out_of_range_push_test() {
        let mut s = seqs(3);
        s.push(3);
        s.push(100);
    }

    #[test]
    fn empty_remaining_test() {
        let mut s = seqs(4);
        for _ in 0..4 {
            s.push(0);
        }
        assert!(s.remaining().is_empty());
        assert_eq!(s.sequence(), &[0, 1, 2, 3]);
    }

    #[test]
    fn many_pushes_auto_test() {
        let mut s = seqs(10);
        for step in 0..10 {
            let i = (step * 7) % s.remaining().len();
            let expected = s.remaining()[i];
            s.push(i);
            assert_eq!(s.sequence().last(), Some(&expected));
        }
    }

    #[test]
    fn permutation_test() {
        let n = 50;
        let mut s = seqs(n);
        for step in 0..n {
            let i = (step * 13 + 5) % s.remaining().len();
            s.push(i);
            assert_eq!(s.remaining().len() + s.sequence().len(), n);
            assert_eq!(s.sequence().len(), step + 1);

            let mut all: Vec<usize> = s.sequence().iter().chain(s.remaining()).copied().collect();
            all.sort_unstable();
            assert_eq!(all, (0..n).collect::<Vec<_>>());
        }
    }

    #[test]
    fn other_type_test() {
        let items: Box<[String]> = ["a", "b", "c", "d"].map(String::from).into();
        let mut s = SequenceBuilder::new(items);
        s.push(2);
        assert_eq!(s.sequence(), ["c"]);
        assert_eq!(s.remaining(), ["b", "a", "d"]);
    }
}