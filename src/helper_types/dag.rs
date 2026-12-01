use std::collections::HashSet;
// better datatypes for edges and verts for compile errors
type Pair<E> = (E, E);
type Edge<E> = (E, E);

#[derive(Debug, Clone)]
pub struct DAG<E> {
    verts: Vec<Pair<E>>,
    edges_1: Vec<Edge<E>>, // edges from the naive alg 1
    edges_2: Vec<Edge<E>>, // edges from the naive alg 2
}

impl<E> Default for DAG<E> {
    fn default() -> Self {
        Self {
            verts: Default::default(),
            edges_1: Default::default(),
            edges_2: Default::default(),
        }
    }
}

impl<E> DAG<E> {
    pub fn new(verts: Vec<Pair<E>>, edges_1: Vec<Edge<E>>, edges_2: Vec<Edge<E>>) -> Self {
        Self {
            verts,
            edges_1,
            edges_2,
        }
    }
}

impl<E: PartialEq + Eq + Copy> DAG<E> {
    pub fn nof_verts(&self) -> usize {
        self.verts.len()
    }

    pub fn nof_edges_type_1(&self) -> usize {
        self.edges_1.len()
    }

    pub fn nof_edges_type_2(&self) -> usize {
        self.edges_2.len()
    }

    pub fn nof_edges(&self) -> usize {
        self.nof_edges_type_1().strict_add(self.nof_edges_type_2())
    }

    pub fn arrows_forward_type_1(&self, idx: usize) -> impl Iterator<Item = usize> + use<'_, E> {
        debug_assert!(idx < self.nof_verts(), "Index of the vertex out of bounds");
        self.edges_1
            .iter()
            .filter_map(move |&(d, d_succ)| (d == self.verts[idx].1).then_some(d_succ))
            // .map(move |d_succ: E| {
            //     (0..self.nof_verts())
            //         .filter(move |&idx| self.verts[idx].1 == d_succ)
            //         .next()
            //         .unwrap_or_else(
            //             || panic!("If a pair with {:?} exists, then it has an index.", d_succ)
            //         )
            // })
            .filter_map(move |d_succ: E| {
                (0..self.nof_verts())
                    .filter(move |&idx| self.verts[idx].1 == d_succ)
                    .next()
            })
    }

    pub fn arrows_forward_type_2(&self, idx: usize) -> impl Iterator<Item = usize> + use<'_, E> {
        debug_assert!(idx < self.nof_verts(), "Index of the vertex out of bounds");
        self.edges_2
            .iter()
            .filter_map(move |&(b, b_succ)| (b == self.verts[idx].0).then_some(b_succ))
            // .map(move |b_succ| {
            //     (0..self.nof_verts())
            //         .filter(move |&idx| self.verts[idx].0 == b_succ)
            //         .next()
            //         .unwrap_or_else(
            //             || panic!("If a pair with {:?} exists, then it has an index.", b_succ)
            //         )
            // })
            .filter_map(move |b_succ| {
                (0..self.nof_verts())
                    .filter(move |&idx| self.verts[idx].0 == b_succ)
                    .next()
            })
    }

    pub fn arrows_forward(&self, idx: usize) -> impl Iterator<Item = usize> + use<'_, E> {
        self.arrows_forward_type_1(idx)
            .chain(self.arrows_forward_type_2(idx))
    }

    pub fn arrows_backwards_type_1(&self, idx: usize) -> impl Iterator<Item = usize> + use<'_, E> {
        debug_assert!(idx < self.nof_verts(), "Index of the vertex out of bounds");
        self.edges_1
            .iter()
            .filter_map(move |&(d_prev, d)| (d == self.verts[idx].1).then_some(d_prev))
            // .map(move |d_succ: E| {
            //     (0..self.nof_verts())
            //         .filter(move |&idx| self.verts[idx].1 == d_succ)
            //         .next()
            //         .unwrap_or_else(
            //             || panic!("If a pair with {:?} exists, then it has an index.", d_succ)
            //         )
            // })
            .filter_map(move |d_prev: E| {
                (0..self.nof_verts())
                    .filter(move |&idx| self.verts[idx].1 == d_prev)
                    .next()
            })
    }

    pub fn arrows_backwards_type_2(&self, idx: usize) -> impl Iterator<Item = usize> + use<'_, E> {
        debug_assert!(idx < self.nof_verts(), "Index of the vertex out of bounds");
        self.edges_2
            .iter()
            .filter_map(move |&(b_prev, b)| (b == self.verts[idx].0).then_some(b_prev))
            // .map(move |b_succ| {
            //     (0..self.nof_verts())
            //         .filter(move |&idx| self.verts[idx].0 == b_succ)
            //         .next()
            //         .unwrap_or_else(
            //             || panic!("If a pair with {:?} exists, then it has an index.", b_succ)
            //         )
            // })
            .filter_map(move |b_prev| {
                (0..self.nof_verts())
                    .filter(move |&idx| self.verts[idx].0 == b_prev)
                    .next()
            })
    }

    pub fn arrows_backwards(&self, idx: usize) -> impl Iterator<Item = usize> + use<'_, E> {
        self.arrows_backwards_type_1(idx)
            .chain(self.arrows_backwards_type_2(idx))
    }

    pub fn push_vertex(&mut self, vertex: Pair<E>) {
        let (b, d) = vertex;

        for &(b_, d_) in self.verts.iter() {
            debug_assert!(b_ != b, "The birth components of vertices are equal");
            debug_assert!(d_ != d, "The death components of vertices are equal");
        }

        self.verts.push(vertex)
    }

    pub fn push_edge_type_1(&mut self, edge: Edge<E>) {
        debug_assert!(
            !self.edges_1.contains(&edge),
            "The edge had been already added"
        );

        self.edges_1.push(edge);
    }

    pub fn push_edge_type_2(&mut self, edge: Edge<E>) {
        debug_assert!(
            !self.edges_2.contains(&edge),
            "The edge had been already added"
        );

        self.edges_2.push(edge);
    }

    pub fn dfs(&self, visited: &mut [bool], longest_from: &mut [usize], curr_idx: usize) {
        if !visited[curr_idx] {
            visited[curr_idx] = true;
            let mut max_nb = 0;
            for idx in self.arrows_forward(curr_idx) {
                self.dfs(visited, longest_from, idx);
                max_nb = max_nb.max(longest_from[idx]);
            }

            longest_from[curr_idx] = longest_from[curr_idx].max(1 + max_nb);
        }
    }

    pub fn longest_path_len(&self) -> usize {
        let mut visited = vec![false; self.nof_verts()];
        let mut longest_from = vec![1; self.nof_verts()];

        let mut longest_path = 0;
        for idx in 0..self.nof_verts() {
            if !visited[idx] {
                self.dfs(&mut visited, &mut longest_from, idx);
            }
            longest_path = longest_path.max(longest_from[idx]);
        }

        longest_path
    }
}

impl<E: PartialEq + Eq + Copy + std::hash::Hash> DAG<E> {
    // returns pairs of nodes in DAG, representing its Hasse diagram
    pub fn hasse_diagram(&self) -> impl Iterator<Item = (Pair<E>, Pair<E>)> + '_ {
        let mut poset = (0..self.verts.len())
            .flat_map(|u| self.arrows_forward(u).map(move |v| (u, v)))
            .collect::<HashSet<_>>();

        /*
           For every u in poset consider the set of its neighbours v.
           Then for every w reachable from w, remove (u, w).

           Finally, if u \in [0 .. nof_verts) is not present as any element of any pair,
            insert it to the poset.

        */

        // fn dfs<E: PartialEq + Eq + Copy + std::hash::Hash>(
        //     u: usize,
        //     v: usize,
        //     dag: &DAG<E>,
        //     poset: &mut HashSet<(usize, usize)>,
        // ) {
        //     for w in dag.neighbours(v) {
        //         poset.remove(&(u, w));
        //         dfs(u, w, dag, poset);
        //     }
        // }
        //
        // for u in 0..self.nof_verts() {
        //     for v in self.neighbours(u) {
        //         dfs(u, v, self, &mut poset);
        //     }
        // }


        
        // for u in 0..self.nof_verts() {
        //     let mut stack = Vec::with_capacity(self.nof_verts());
        //     let mut visited = vec![false; self.nof_verts()];
        //     visited[u] = true;
        //     // w are "second neighbours" of u
        //     stack.extend(
        //         self.arrows_forward(u)
        //             .flat_map(|v| self.arrows_forward(v))
        //     );  
        //     while let Some(v) = stack.pop() {
        //         if !visited[v] {
        //             visited[v] = true;
        //             poset.remove(&(u, v));
        //             stack.extend(self.arrows_forward(v));
        //         }
        //     }
        // }

        // for u in 0..self.nof_verts() {
        //     if poset.iter().all(|&(x, y)| x != u && y != u) {
        //         poset.insert((u, u));
        //     }
        // }

        poset
            .into_iter()
            .map(|(x, y)| (self.verts[x], self.verts[y]))
    }
}

impl<E: Eq + Copy + std::fmt::Debug> DAG<E> {
    /*
    pub fn to_graphviz(&self, name: Option<String>) -> String {
        let name = name.unwrap_or(String::new());

        let edges = (0..self.nof_verts())
            .flat_map(|idx| self.neighbours(idx).map(move |nb| (idx, nb)))
            .collect::<Vec<(usize, usize)>>();
        let nodes = (0..self.nof_verts())
            .filter(|idx| edges.iter().all(|(idx1, idx2)| idx != idx1 && idx != idx2))
            .collect::<Vec<usize>>();

        edges
            .into_iter()
            .map(|(idx_1, idx_2)| format!("{:?} -> {:?}", self.verts[idx_1], self.verts[idx_2]))
            .chain(
                nodes
                    .into_iter()
                    .map(|idx| format!("{:?}", self.verts[idx])),
            )
            .collect::<Vec<_>>()
            .join("\n")
    }
    */
}

#[cfg(test)]
mod test {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn default() {
        let dag = DAG::<u8>::default();
        assert_eq!(dag.verts, vec![]);
        assert_eq!(dag.edges_1, vec![]);
        assert_eq!(dag.edges_2, vec![]);
        assert_eq!(dag.longest_path_len(), 0);
    }

    fn test<'a>() -> DAG<&'a str> {
        let mut dag = DAG::default();

        dag.push_vertex(("a", "A"));
        dag.push_vertex(("b", "B"));
        dag.push_vertex(("c", "C"));
        dag.push_vertex(("d", "D"));
        dag.push_vertex(("e", "E"));
        dag.push_vertex(("f", "F"));

        dag.push_edge_type_1(("A", "B"));
        dag.push_edge_type_1(("A", "C"));
        dag.push_edge_type_2(("a", "b"));
        dag.push_edge_type_2(("b", "c"));
        dag.push_edge_type_1(("C", "D"));
        dag.push_edge_type_2(("d", "f"));
        dag.push_edge_type_1(("D", "E"));
        dag.push_edge_type_1(("D", "F"));
        dag.push_edge_type_2(("e", "f"));

        dag
    }

    #[test]
    fn neighbours_type_1() {
        let dag = test();
//         println!("{:?}", dag);
        assert_eq!(
            dag.arrows_forward_type_1(0).collect::<BTreeSet<_>>(),
            BTreeSet::from([1, 2])
        );
        assert_eq!(
            dag.arrows_forward_type_1(1).collect::<BTreeSet<_>>(),
            BTreeSet::from([])
        );
        assert_eq!(
            dag.arrows_forward_type_1(2).collect::<BTreeSet<_>>(),
            BTreeSet::from([3])
        );
        assert_eq!(
            dag.arrows_forward_type_1(3).collect::<BTreeSet<_>>(),
            BTreeSet::from([4, 5])
        );
        assert_eq!(
            dag.arrows_forward_type_1(4).collect::<BTreeSet<_>>(),
            BTreeSet::from([])
        );
        assert_eq!(
            dag.arrows_forward_type_1(5).collect::<BTreeSet<_>>(),
            BTreeSet::from([])
        );
    }

    #[test]
    fn neighbours_type_2() {
        let dag = test();
//         println!("{:?}", dag);
        assert_eq!(
            dag.arrows_forward_type_2(0).collect::<BTreeSet<_>>(),
            BTreeSet::from([1])
        );
        assert_eq!(
            dag.arrows_forward_type_2(1).collect::<BTreeSet<_>>(),
            BTreeSet::from([2])
        );
        assert_eq!(
            dag.arrows_forward_type_2(2).collect::<BTreeSet<_>>(),
            BTreeSet::from([])
        );
        assert_eq!(
            dag.arrows_forward_type_2(3).collect::<BTreeSet<_>>(),
            BTreeSet::from([5])
        );
        assert_eq!(
            dag.arrows_forward_type_2(4).collect::<BTreeSet<_>>(),
            BTreeSet::from([5])
        );
        assert_eq!(
            dag.arrows_forward_type_2(5).collect::<BTreeSet<_>>(),
            BTreeSet::from([])
        );
    }

    #[test]
    fn longest_path() {
        let dag = test();
        assert_eq!(dag.longest_path_len(), 6);
    }

    #[test]
    fn hasse_diagram() {
        let mut dag = test();
        dag.verts.push(("h", "H"));
        let hasse_diag = dag.hasse_diagram();
        assert_eq!(
            hasse_diag.collect::<HashSet<_>>(),
            HashSet::<_>::from([
                (("a", "A"), ("b", "B")),
                (("b", "B"), ("c", "C")),
                (("c", "C"), ("d", "D")),
                (("d", "D"), ("e", "E")),
                (("e", "E"), ("f", "F")),
                (("h", "H"), ("h", "H")),
            ])
        );
    }
}
