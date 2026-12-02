use crate::{algebra::field::Field, complex::{Complex, ComplexBuilder}, helper_types::ShortStr};


pub fn geometric_dunce_hat<F: Field>() -> Complex<ShortStr<4>, F> {
    let mut builder = ComplexBuilder::new();
    let a_vert = (0, "A").into();
    let b_vert = (0, "B").into();
    let c_vert = (0, "C").into();
    let a_edge = (1, "a").into();
    let b_edge = (1, "b").into();
    let c_edge = (1, "c").into();
    let d_edge = (1, "d").into();
    let e_edge = (1, "e").into();
    let f_edge = (1, "f").into();
    let g_edge = (1, "g").into();
    let h_edge = (1, "h").into();
    let ade_triangle = (2, "ade").into();
    let aef_triangle = (2, "aef").into();
    let bfg_triangle = (2, "bfg").into();
    let bgh_triangle = (2, "bgh").into();
    let ach_triangle = (2, "ach").into();
    let bcd_triangle = (2, "bcd").into();

    let one = F::one();

    builder.push_boundary(a_edge, b_vert, one);
    builder.push_boundary(a_edge, a_vert, -one);

    builder.push_boundary(b_edge, b_vert, one);
    builder.push_boundary(b_edge, a_vert, -one);

    builder.push_boundary(c_edge, c_vert, one);
    builder.push_boundary(c_edge, a_vert, -one);

    builder.push_boundary(e_edge, c_vert, one);
    builder.push_boundary(e_edge, a_vert, -one);

    builder.push_boundary(g_edge, c_vert, one);
    builder.push_boundary(g_edge, a_vert, -one);

    builder.push_boundary(d_edge, c_vert, one);
    builder.push_boundary(d_edge, b_vert, -one);

    builder.push_boundary(f_edge, c_vert, one);
    builder.push_boundary(f_edge, b_vert, -one);

    builder.push_boundary(h_edge, c_vert, one);
    builder.push_boundary(h_edge, b_vert, -one);

    builder.push_boundary(bcd_triangle, b_edge, one);
    builder.push_boundary(bcd_triangle, c_edge, -one);
    builder.push_boundary(bcd_triangle, d_edge, one);

    builder.push_boundary(ade_triangle, a_edge, -one);
    builder.push_boundary(ade_triangle, d_edge, -one);
    builder.push_boundary(ade_triangle, e_edge, one);

    builder.push_boundary(aef_triangle, a_edge, one);
    builder.push_boundary(aef_triangle, e_edge, -one);
    builder.push_boundary(aef_triangle, f_edge, one);

    builder.push_boundary(bfg_triangle, b_edge, -one);
    builder.push_boundary(bfg_triangle, f_edge, -one);
    builder.push_boundary(bfg_triangle, g_edge, one);

    builder.push_boundary(bgh_triangle, b_edge, one);
    builder.push_boundary(bgh_triangle, g_edge, -one);
    builder.push_boundary(bgh_triangle, h_edge, one);

    builder.push_boundary(ach_triangle, a_edge, -one);
    builder.push_boundary(ach_triangle, c_edge, one);
    builder.push_boundary(ach_triangle, h_edge, -one);

    builder.try_into().expect("This is a correct complex")
}