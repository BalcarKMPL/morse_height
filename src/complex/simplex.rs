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
            len: len,
        }
    }
}

impl<E: Copy + Ord + Debug, const N: usize, const M: usize> From<[E; M]> for Simplex<E, N> {
    fn from(tab: [E; M]) -> Self {
        Simplex::from_iter(tab.into_iter())
    }
}



#[cfg(test)]
mod test {
    use super::*;
    use std::cmp::Ordering;
    use std::collections::{BTreeMap, BTreeSet};

    type S = Simplex<u32, 6>;

    fn simplex(v: &[u32]) -> S {
        v.iter().copied().collect()
    }

    // ---- helpers ----

    /// k vertices, deliberately not consecutive: 1, 4, 7, ...
    fn verts(k: usize) -> Vec<u32> {
        (0..k as u32).map(|i| 3 * i + 1).collect()
    }

    /// All subsets of `v` (including empty and full), each in the original order.
    fn subsets(v: &[u32]) -> Vec<Vec<u32>> {
        (0u32..1 << v.len())
            .map(|mask| {
                (0..v.len())
                    .filter(|&i| (mask >> i) & 1 == 1)
                    .map(|i| v[i])
                    .collect()
            })
            .collect()
    }

    /// All non-empty subsets, i.e. all faces including the simplex itself.
    fn expected_faces(v: &[u32]) -> BTreeSet<S> {
        subsets(v)
            .into_iter()
            .filter(|s| !s.is_empty())
            .map(|s| simplex(&s))
            .collect()
    }

    /// The textbook boundary: omit vertex i, with sign (-1)^i.
    fn expected_boundary(v: &[u32]) -> BTreeMap<S, i32> {
        (0..v.len())
            .map(|i| {
                let face: Vec<u32> = v
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != i)
                    .map(|(_, &x)| x)
                    .collect();
                (simplex(&face), if i % 2 == 0 { 1 } else { -1 })
            })
            .collect()
    }

    /// Every non-empty subset of 4 vertices, as simplices.
    fn pool() -> Vec<S> {
        subsets(&verts(4))
            .into_iter()
            .filter(|s| !s.is_empty())
            .map(|s| simplex(&s))
            .collect()
    }

    fn choose(n: usize, k: usize) -> usize {
        (0..k).fold(1, |acc, i| acc * (n - i) / (i + 1))
    }

    // ---- construction ----

    #[test]
    fn collecting_ignores_input_order() {
        assert_eq!(simplex(&[2, 0, 1]), simplex(&[0, 1, 2]));
        assert_eq!(simplex(&[9, 4]), simplex(&[4, 9]));
    }

    #[test]
    fn accepts_between_one_and_n_vertices() {
        for k in 1..=6 {
            let _ = simplex(&verts(k));
        }
        let _: Simplex<u32, 1> = [5u32].into_iter().collect();
    }

    #[test]
    #[should_panic]
    fn empty_simplex_panics() {
        let _: S = std::iter::empty::<u32>().collect();
    }

    #[test]
    #[should_panic]
    fn more_than_n_vertices_panics() {
        let _ = simplex(&verts(7)); // N = 6
    }

    #[test]
    #[should_panic]
    fn two_vertices_in_a_one_vertex_simplex_panics() {
        let _: Simplex<u32, 1> = [1u32, 2].into_iter().collect();
    }

    // ---- dim ----

    #[test]
    fn dim_is_vertex_count_minus_one() {
        for k in 1..=6 {
            assert_eq!(simplex(&verts(k)).dim(), k - 1);
        }
    }

    // ---- Ord ----

    #[test]
    fn ord_is_a_consistent_total_order() {
        let pool = pool();
        let unique: BTreeSet<&S> = pool.iter().collect();
        assert_eq!(unique.len(), pool.len(), "distinct vertex sets must be distinct simplices");

        for a in &pool {
            assert_eq!(a.cmp(a), Ordering::Equal);
            for b in &pool {
                assert_eq!(a.cmp(b), b.cmp(a).reverse(), "antisymmetry");
                assert_eq!(a == b, a.cmp(b) == Ordering::Equal, "Eq agrees with Ord");
                for c in &pool {
                    if a <= b && b <= c {
                        assert!(a <= c, "transitivity");
                    }
                }
            }
        }
    }

    // ---- faces ----

    #[test]
    fn faces_of_a_vertex_is_itself() {
        assert_eq!(simplex(&[4]).faces(), vec![simplex(&[4])]);
    }

    #[test]
    fn faces_of_an_edge() {
        let got: BTreeSet<S> = simplex(&[3, 7]).faces().into_iter().collect();
        let want = BTreeSet::from([simplex(&[3]), simplex(&[7]), simplex(&[3, 7])]);
        assert_eq!(got, want);
    }

    #[test]
    fn faces_are_exactly_the_nonempty_subsets_with_no_duplicates() {
        for k in 1..=6 {
            let v = verts(k);
            let faces = simplex(&v).faces();
            assert_eq!(faces.len(), (1 << k) - 1, "k = {k}");
            let got: BTreeSet<S> = faces.into_iter().collect();
            assert_eq!(got.len(), (1 << k) - 1, "k = {k}: duplicate faces");
            assert_eq!(got, expected_faces(&v), "k = {k}");
        }
    }

    #[test]
    fn faces_by_dimension_follow_binomial_counts() {
        for k in 1..=6 {
            let faces = simplex(&verts(k)).faces();
            for d in 0..k {
                let count = faces.iter().filter(|f| f.dim() == d).count();
                assert_eq!(count, choose(k, d + 1), "k = {k}, d = {d}");
            }
        }
    }

    #[test]
    fn faces_include_the_simplex_itself_exactly_once() {
        for k in 1..=6 {
            let s = simplex(&verts(k));
            assert_eq!(s.faces().iter().filter(|f| **f == s).count(), 1, "k = {k}");
        }
    }

    // ---- boundary ----

    #[test]
    fn boundary_of_a_vertex_is_empty() {
        assert!(simplex(&[4]).boundary_with_coeff().collect_vec().is_empty());
    }

    #[test]
    fn boundary_of_an_edge() {
        let got: BTreeMap<S, i32> = simplex(&[3, 7]).boundary_with_coeff().into_iter().collect();
        let want = BTreeMap::from([(simplex(&[7]), 1), (simplex(&[3]), -1)]);
        assert_eq!(got, want);
    }

    #[test]
    fn boundary_of_a_triangle() {
        let got: BTreeMap<S, i32> = simplex(&[0, 1, 2]).boundary_with_coeff().into_iter().collect();
        let want = BTreeMap::from([
            (simplex(&[1, 2]), 1),
            (simplex(&[0, 2]), -1),
            (simplex(&[0, 1]), 1),
        ]);
        assert_eq!(got, want);
    }

    #[test]
    fn boundary_of_a_tetrahedron() {
        let got: BTreeMap<S, i32> = simplex(&[0, 1, 2, 3]).boundary_with_coeff().into_iter().collect();
        let want = BTreeMap::from([
            (simplex(&[1, 2, 3]), 1),
            (simplex(&[0, 2, 3]), -1),
            (simplex(&[0, 1, 3]), 1),
            (simplex(&[0, 1, 2]), -1),
        ]);
        assert_eq!(got, want);
    }

    #[test]
    fn boundary_matches_the_definition_in_every_dimension() {
        for k in 2..=6 {
            let v = verts(k);
            let b = simplex(&v).boundary_with_coeff().collect_vec();
            assert_eq!(b.len(), k, "k = {k}: one face per omitted vertex");
            let got: BTreeMap<S, i32> = b.into_iter().collect();
            assert_eq!(got.len(), k, "k = {k}: duplicate faces in boundary");
            assert_eq!(got, expected_boundary(&v), "k = {k}");
        }
    }

    #[test]
    fn boundary_of_boundary_is_zero() {
        for k in 3..=6 {
            let s = simplex(&verts(k));
            let mut total: BTreeMap<S, i32> = BTreeMap::new();
            for (f, c1) in s.boundary_with_coeff() {
                for (g, c2) in f.boundary_with_coeff() {
                    *total.entry(g).or_insert(0) += c1 * c2;
                }
            }
            assert!(total.values().all(|&c| c == 0), "k = {k}: {total:?}");
        }
    }

    // ---- bd ----

    #[test]
    fn bd_of_a_vertex_is_empty() {
        let vertex = simplex(&[4]);
        let bd = vertex.boundary().collect_vec();
        println!("{:?}", bd);
        assert!(bd.is_empty());
    }

    #[test]
    fn bd_is_the_set_of_faces_in_boundary() {
        for k in 2..=6 {
            let s = simplex(&verts(k));
            let want: BTreeSet<S> = s.boundary_with_coeff().into_iter().map(|(f, _)| f).collect();
            let bd = s.boundary().collect_vec();
            assert_eq!(bd.len(), k, "k = {k}");
            let got: BTreeSet<S> = bd.into_iter().collect();
            assert_eq!(got, want, "k = {k}");
        }
    }

    #[test]
    fn bd_consists_of_codimension_one_faces() {
        for k in 2..=6 {
            let s = simplex(&verts(k));
            assert!(s.boundary().collect_vec().iter().all(|f| f.dim() + 1 == s.dim()), "k = {k}");
        }
    }

    // ---- boundary_coefficient ----

    #[test]
    fn coefficients_of_a_triangle() {
        let t = simplex(&[0, 1, 2]);
        assert_eq!(t.bd_coeff(&simplex(&[1, 2])), 1);
        assert_eq!(t.bd_coeff(&simplex(&[0, 2])), -1);
        assert_eq!(t.bd_coeff(&simplex(&[0, 1])), 1);
    }

    #[test]
    fn coefficient_is_zero_for_non_boundary_faces() {
        let s = simplex(&[0, 1, 2]);
        assert_eq!(s.bd_coeff(&s), 0); // itself
        assert_eq!(s.bd_coeff(&simplex(&[0])), 0); // codimension 2
        assert_eq!(s.bd_coeff(&simplex(&[0, 5])), 0); // not a subset
        assert_eq!(s.bd_coeff(&simplex(&[7, 8])), 0); // disjoint
        assert_eq!(s.bd_coeff(&simplex(&[0, 1, 2, 3])), 0); // a coface
        assert_eq!(s.bd_coeff(&simplex(&[0, 1, 3])), 0); // same dimension
    }

    #[test]
    fn coefficients_of_a_vertex_are_all_zero() {
        let v = simplex(&[4]);
        assert_eq!(v.bd_coeff(&v), 0);
        assert_eq!(v.bd_coeff(&simplex(&[1])), 0);
        assert_eq!(v.bd_coeff(&simplex(&[4, 5])), 0);
    }

    #[test]
    fn coefficients_agree_with_boundary() {
        for k in 2..=5 {
            let v = verts(k);
            let s = simplex(&v);
            let b: BTreeMap<S, i32> = s.boundary_with_coeff().into_iter().collect();
            for f in expected_faces(&v) {
                let want = b.get(&f).copied().unwrap_or(0);
                assert_eq!(s.bd_coeff(&f), want, "k = {k}, face = {f:?}");
            }
        }
    }

    #[test]
    fn coefficients_are_in_range_and_only_nonzero_one_dimension_down() {
        let pool = pool();
        for a in &pool {
            for b in &pool {
                let c = a.bd_coeff(b);
                assert!((-1..=1).contains(&c), "{a:?}, {b:?}: {c}");
                if c != 0 {
                    assert_eq!(b.dim() + 1, a.dim(), "{a:?}, {b:?}");
                }
            }
        }
    }

    #[test]
    fn coefficients_work_across_different_n() {
        let t: Simplex<u32, 3> = [0u32, 1, 2].into_iter().collect();
        let first: Simplex<u32, 2> = [1u32, 2].into_iter().collect();
        let second: Simplex<u32, 6> = [0u32, 2].into_iter().collect();
        assert_eq!(t.bd_coeff(&first), 1);
        assert_eq!(t.bd_coeff(&second), -1);
    }

    // ---- other vertex types ----

    fn check_triangle<E: Etiquette>(a: E, b: E, c: E) {
        // assumes a < b < c
        let edge = |v: [E; 2]| -> Simplex<E, 3> { v.into_iter().collect() };
        let tri: Simplex<E, 3> = [c, a, b].into_iter().collect();
        let got: BTreeMap<Simplex<E, 3>, i32> = tri.boundary_with_coeff().into_iter().collect();
        let want = BTreeMap::from([(edge([b, c]), 1), (edge([a, c]), -1), (edge([a, b]), 1)]);
        assert_eq!(got, want);
    }

    #[test]
    fn works_with_char_vertices() {
        check_triangle('a', 'b', 'c');
    }

    #[test]
    fn works_with_negative_vertices() {
        check_triangle(-3i8, 0, 4);
    }
}

#[cfg(test)]
mod fromstr_test {
    type S<E> = Simplex<E, 3>;
    use super::*;

    #[test]
    fn simple_test() {
        assert_eq!(
            "[1, 2, 3]".parse::<S<i32>>(),
            Ok([1, 2, 3].into_iter().collect())
        );
        assert_eq!(
            "[42]".parse::<S<i32>>(),
            Ok([42].into_iter().collect())
        );
        assert_eq!(
            "[true, false, true]".parse::<S<bool>>(),
            Ok([true, false, true].into_iter().collect())
        );
    }

    #[test]
    fn whitespaces_test() {
        let input = "  \n\t [  10 ,   -20 ,\t30\n ]  \t ";
        assert_eq!(
            input.parse::<S<i32>>(),
            Ok([10, -20, 30].into_iter().collect())
        );

        assert_eq!(
            "[1,2,3]".parse::<S<i32>>(),
            Ok([1, 2, 3].into_iter().collect())
        );
    }

    #[test]
    #[should_panic]
    fn empty_simplex_test() {
        assert_eq!(
            "[]".parse::<S<i32>>(),
            Ok(std::iter::empty().collect())
        );
    }

    #[test]
    #[should_panic]
    fn empty_simplex_test_2() {
        assert_eq!(
            "   [   \n\t  ]  ".parse::<S<i32>>(),
            Ok(std::iter::empty().collect())
        );
    }

    #[test]
    fn ill_string_test() {
        let invalid_int = "  [1, two, 3]  ";
        assert_eq!(
            invalid_int.parse::<S<i32>>(),
            Err(invalid_int.to_string())
        );

        let overflow = "[1, 999999999999999999999]";
        assert_eq!(
            overflow.parse::<S<i32>>(),
            Err(overflow.to_string())
        );
    }

    #[test]
    #[should_panic]
    fn too_much_verticies_test() {
        let _: Result<S<i32>, String> = "[1,2,3,4,5,6,7,8,9]".parse();
    }
}