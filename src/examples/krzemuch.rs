use std::str::FromStr;

use crate::{algebra::field::Field, complex::{CellLabel, Complex, ComplexBuilder}, helper_types::ShortStr};

/// Regular subdivision of the complex of `matrix_dunce_hat`:
/// every loop is cut into 3 edges and every 2-cell is coned to a new vertex.
/// Labels (at most 3 characters):
///   v            the original vertex
///   x1..x3,y1..y3  the subdivision vertices of loop i
///   c1..c3       the cone vertex of 2-cell j
///   a{i}{t}      t-th arc of loop i (t = 1: v->x_i, 2: x_i->y_i, 3: y_i->v)
///   r{j}{t}      radial edge of 2-cell j from c_j to the t-th vertex of its boundary walk
///   T{j}{t}      triangle of 2-cell j between radials t and t+1
pub fn matrix_dunce_hat_subdivided<F: Field>() -> Complex<ShortStr<3>, F> {
    let m_array = [
        [1, 1, 1],
        [1, 1, 0],
        [0, 1, 1],
    ];
    let nrows = 3;
    let ncols = 3;

    let one = F::one();
    let minus_one = -one;

    let lab = |d, s: String| -> CellLabel<ShortStr<3>> {
        (d, ShortStr::new(&s)).into()
    };

    let v = lab(0, "v".to_string());
    let x: Vec<CellLabel<ShortStr<3>>> = (1..=nrows).map(|i| lab(0, format!("x{i}"))).collect();
    let y: Vec<CellLabel<ShortStr<3>>> = (1..=nrows).map(|i| lab(0, format!("y{i}"))).collect();

    let mut builder = ComplexBuilder::new();
    builder.push_cell(v);

    // Arcs of the subdivided loops: v -> x_i -> y_i -> v.
    // The boundary of an edge is (head) - (tail).
    let mut arc: Vec<[CellLabel<ShortStr<3>>; 3]> = Vec::new();
    for i in 0..nrows {
        let a = [
            lab(1, format!("a{}1", i + 1)),
            lab(1, format!("a{}2", i + 1)),
            lab(1, format!("a{}3", i + 1)),
        ];
        let tails = [v, x[i], y[i]];
        let heads = [x[i], y[i], v];
        for t in 0..3 {
            builder.push_boundary(a[t], heads[t], one);
            builder.push_boundary(a[t], tails[t], minus_one);
        }
        arc.push(a);
    }

    // Each 2-cell j is coned to a new vertex c_j along its boundary walk.
    for j in 0..ncols {
        let rows: Vec<usize> = (0..nrows).filter(|&i| m_array[i][j] == 1).collect();
        let c = lab(0, format!("c{}", j + 1));

        // Boundary walk v x_i y_i v x_i' y_i' ... and the arc leaving each walk vertex.
        let mut walk = Vec::new();
        let mut arcs = Vec::new();
        for &i in &rows {
            walk.extend([v, x[i], y[i]]);
            arcs.extend([arc[i][0], arc[i][1], arc[i][2]]);
        }
        let k = walk.len();

        // Radial edges c_j -> walk[t].
        let radials: Vec<CellLabel<ShortStr<3>>> =
            (0..k).map(|t| lab(1, format!("r{}{}", j + 1, t))).collect();
        for t in 0..k {
            builder.push_boundary(radials[t], walk[t], one);
            builder.push_boundary(radials[t], c, minus_one);
        }

        // Triangle c_j -> walk[t] -> walk[t+1] -> c_j.
        for t in 0..k {
            let tri = lab(2, format!("T{}{}", j + 1, t));
            builder.push_boundary(tri, radials[t], one);
            builder.push_boundary(tri, arcs[t], one);
            builder.push_boundary(tri, radials[(t + 1) % k], minus_one);
        }
    }

    builder.try_into().unwrap()
}
