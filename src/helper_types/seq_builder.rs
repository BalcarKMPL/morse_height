use std::fmt::Debug;

/// This struct emulates building a sequence (self.sequence()) 
/// with elements of a set (self.remaining()) one by one.
#[derive(Clone)]
pub struct SequenceBuilder<T> {
    tab: Box<[T]>,
    len: usize,
}

impl<T> SequenceBuilder<T> {
    pub fn new(tab: Box<[T]>) -> Self {
        SequenceBuilder { tab, len: 0 }
    }

    pub fn len(&self) -> usize {
        self.sequence().len()
    }

    pub fn remaining(&self) -> &[T] {
        &self.tab[self.len..]
    }

    pub fn sequence(&self) -> &[T] {
        &self.tab[..self.len]
    }

    pub fn get_buffer(self) -> Box<[T]> {
        self.tab
    }
}

impl<T: Debug> Debug for SequenceBuilder<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "\nInserted: {:?}\nRemaining: {:?}", self.sequence(), self.remaining())
    }
}

impl<T: Debug> SequenceBuilder<T> {
    pub fn push(&mut self, index: usize) {
        assert!(index < self.remaining().len(), "SequenceBuilder tried to push element with index = {}. {:?}", index, self);
        self.tab.swap(self.len, self.len + index);
        self.len += 1;
    }
}

impl<T: Eq> SequenceBuilder<T> {
    pub fn find_idx_of_remaining(&self, key: &T) -> Option<usize> {
        self.remaining().iter().position(|v| v.eq(key))
    }
}
