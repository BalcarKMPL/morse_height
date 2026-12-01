use std::{cmp::Ordering, collections::BTreeSet, fmt::{Debug, Display}, mem::MaybeUninit, str::FromStr};

use itertools::Itertools;

use crate::{complex::CellLabel, helper_types::{ArrayIter, Etiquette}};

#[derive(Clone, Copy)]
pub struct Simplex<E: Copy, const N: usize> {
    points: [E; N],
    len: usize,
}

impl<E: Etiquette, const N: usize> Simplex<E, N> {
    pub fn dim(&self) -> usize {
        self.len - 1
    }

    pub fn bd_coeff<const M: usize>(&self, face: &Simplex<E, M>) -> i32 {
        if self.len != face.len + 1 { return 0; }
        let res = self
            .points()
            .iter()
            .enumerate()
            .filter(|(_, v)| 
                face
                    .points()
                    .iter()
                    .all(|w| *w != **v)
            )
            .exactly_one();
        match res {
            Err(_) => { 0 },
            Ok((index, _)) => {
                let x = (index % 2) as i32;    //    0,  1
                1 - 2 * x                           //   1, -1
                // 2 * x - 1                           //  -1,  1
            },
        }
    }

    pub fn boundary_with_coeff(&self) -> impl Iterator<Item = (Simplex<E, N>, i32)> {
        (0..self.len).take((self.len == 1).then_some(0).unwrap_or(N)).map(|i| {
            let mut s = *self;
            s.len -= 1;
            s.points[i..].rotate_left(1);
            (s, 1 - 2 * ((i % 2) as i32))
        })
    }

    pub fn faces(&self) -> Vec<Simplex<E, N>> {
        let len = self.len;
        let mut res = Vec::with_capacity(2usize.pow(len as u32));

        for temp in ArrayIter::new([2; N]) {
            if temp.iter().all(|v| *v == 0) {
                continue;
            }
            if len < N && temp[len] == 1 {
                break;
            }

            res.push(
                self
                    .points()
                    .iter()
                    .zip(temp.into_iter())
                    .filter(|(_, i)| *i == 1)
                    .map(|(v, _)| *v)
                    .collect()
            );
        }

        res
    }

    pub fn boundary(&self) -> impl Iterator<Item = Simplex<E, N>> {
        self.boundary_with_coeff().map(|(s, _)| s)
    }

    pub fn points(&self) -> &[E] {
        &self.points[..self.len]
    }

    pub fn is_face_of<const M: usize>(&self, coface: &Simplex<E, M>) -> bool {
        self.points().iter().all(|v| coface.points().iter().any(|w| w == v))
    }

    pub fn first_vertex(&self) -> E {
        self.points[0]
    }

    pub fn last_vertex(&self) -> E {
        self.points[self.len - 1]
    }
}

fn ord<E: Etiquette, const N: usize>(first: &Simplex<E, N>, second: &Simplex<E, N>) -> Ordering {
    let mut it1 = first.points().iter();
    let mut it2 = second.points().iter();

    loop {
        match (it1.next(), it2.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x1), Some(x2)) => {
                let o = x1.cmp(x2);
                if o.is_ne() {
                    return o;
                }
            }
        }
    }
}

impl<E: Etiquette, const N: usize> PartialEq for Simplex<E, N> {
    fn eq(&self, other: &Self) -> bool {
        ord(self, other).is_eq()
    }
}

impl<E: Etiquette, const N: usize> Eq for Simplex<E, N> {

}

impl<E: Etiquette, const N: usize> PartialOrd for Simplex<E, N> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(ord(self, &other))
    }
}

impl<E: Etiquette, const N: usize> Ord for Simplex<E, N> {
    fn cmp(&self, other: &Self) -> Ordering {
        ord(self, &other)
    }
}

impl<E: Etiquette, const N: usize> Display for Simplex<E, N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.print(f)
    }
}

impl<E: Etiquette, const N: usize> Debug for Simplex<E, N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.print(f)
    }
}

impl<E: Etiquette, const N: usize> Etiquette for Simplex<E, N> {
    fn print(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        if self.len == 0 {
            write!(f, "[]")?;
            return Ok(());
        }
        let mut it = self.points().iter();
        write!(f, "[")?;
        it.next()
            .expect("Excluded empty simplex case in early if")
            .print(f)?;
        for temp in it {
            write!(f, ", ")?;
            temp.print(f)?;
        }
        write!(f, "]")
    }
}

impl<E: Etiquette, const N: usize> FromStr for Simplex<E, N> {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();

        // Strip outer '[' and ']'
        let inner = trimmed
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .ok_or_else(|| s.to_string())?;

        let inner = inner.trim();

        // Handle an empty list like "[]" or "[   ]"
        if inner.is_empty() {
            return Ok(std::iter::empty().collect())
        }

        // Split by comma, trim each element, parse into E, and collect into S<E>
        inner
            .split(',')
            .map(|item| {
                // println!("\t\t{}", item);
                let res = item.trim().parse::<E>();
                // println!("\t\t{:?}", res);
                res
            })
            .collect::<Result<Simplex<E, N>, _>>()
            .map_err(|_| s.to_string())
    }
}

impl<E: Etiquette, const N: usize> From<Simplex<E, N>> for CellLabel<Simplex<E, N>> {
    fn from(value: Simplex<E, N>) -> Self {
        (value.dim(), value).into()
    }
}

impl<E: Copy + Ord + Debug, const N: usize> FromIterator<E> for Simplex<E, N> {
    fn from_iter<T: IntoIterator<Item = E>>(iter: T) -> Self {
        let set: BTreeSet<E> = iter.into_iter().collect();

        if set.is_empty() {
            panic!("Tried to create empty simplex (simplex spanned by zero verticies)");
        }
        if set.len() > N {
            let v = Vec::from_iter(set.into_iter());
            panic!("Tried to create too big simplex from vertices: {:?}, when the max number of verticies is {}", v, N);
        }

        let mut tab: MaybeUninit<[E; N]> = MaybeUninit::uninit();
        let iter = set.into_iter().enumerate();

        let mut len = 0;
        for (i, e) in iter {
            // tab[i].write(e);
            unsafe {
                *tab.assume_init_mut().get_mut(i).unwrap() = e;
            }
            len += 1;
        }

        Simplex {
            points: unsafe { tab.assume_init() },
            len,
        }
    }
}

impl<E: Copy + Ord + Debug, const N: usize, const M: usize> From<[E; M]> for Simplex<E, N> {
    fn from(tab: [E; M]) -> Self {
        Simplex::from_iter(tab.into_iter())
    }
}
