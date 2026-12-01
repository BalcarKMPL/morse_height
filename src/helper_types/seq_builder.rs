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
        assert!(index < self.remaining().len(), "SequenceBuilder tried to push element with index = {}. {:?}", index, self);
        self.buf.swap(self.split, self.split + index);
        self.split += 1;
    }
}

impl<T: Eq> SequenceBuilder<T> {
    pub fn find_idx_of_remaining(&self, key: &T) -> Option<usize> {
        self.remaining().iter().position(|v| v.eq(key))
    }
}
