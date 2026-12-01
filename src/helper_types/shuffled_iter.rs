use rand::seq::SliceRandom;

pub trait ShuffledIterable<T> {
    fn shuffled_iter<'a>(&'a self) -> ShuffledIterator<'a, T>;
}

pub struct ShuffledIterator<'a, T> {
    slice: &'a [T],
    indicies: Box<[usize]>,
    next: usize,
}

impl<'a, T> Iterator for ShuffledIterator<'a, T> {
    type Item = (usize, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        if self.next == self.slice.len() { return None; }

        let res = (self.next, self.slice.get(self.indicies[self.next]).unwrap());
        self.next += 1;
        Some(res)
    }
}

impl<T> ShuffledIterable<T> for [T] {
    fn shuffled_iter<'a>(&'a self) -> ShuffledIterator<'a, T> {
        let len = self.len();
        let mut idxs: Vec<usize> = (0..len).collect();
        idxs.shuffle(&mut rand::rng());
        ShuffledIterator { slice: self, indicies: idxs.into(), next: 0 }
    }
}