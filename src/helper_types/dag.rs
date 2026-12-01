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
