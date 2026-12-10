use rayon::prelude::*;
use std::time::{Duration, Instant};

use debug_print::debug_println;

use crate::detailed_println;
use crate::{
    algebra::field::Field,
    complex::{Complex, FilteredComplex, PartialFilter},
    helper_types::Etiquette,
};

pub struct Searcher;

impl Searcher {
    pub fn new_coupled_exhaustive<'a, E: Etiquette, F: Field>(
        complex: &'a Complex<E, F>,
    ) -> (usize, FilteredComplex<'a, E, F>, u128, Duration) {
        let t0 = Instant::now();
        let init = vec![(PartialFilter::new(complex), vec![], vec![])];

        // 1) sequential expansion until there is enough work
        let split = 8 * rayon::current_num_threads();
        let (best0, c0, frontier) = Self::coupled_run(complex, init, split);
println!("frontier = {}, leaves so far = {}, threads = {}", frontier.len(), c0, rayon::current_num_threads());

        // 2) each frontier node is an independent DFS
        let (best, counter) = frontier
            .into_par_iter()
            .map(|node| {
                let (b, c, _) = Self::coupled_run(complex, vec![node], usize::MAX);
                (b, c)
            })
            .reduce(|| (None, 0), Self::merge);
        let (best, counter) = Self::merge((best0, c0), (best, counter));
        // see merge below; add c0 to counter

        let (h, fc) = best.unwrap();
        (h, fc, counter + c0, t0.elapsed())
    }

    fn coupled_run<'a, E: Etiquette, F: Field + Send + Sync>(
        complex: &'a Complex<E, F>,
        mut stack: Vec<(PartialFilter<'a, E, F>, Vec<usize>, Vec<(usize, usize)>)>,
        split_at: usize, // usize::MAX = run to completion
    ) -> (
        Option<(usize, FilteredComplex<'a, E, F>)>,
        u128,
        Vec<(PartialFilter<'a, E, F>, Vec<usize>, Vec<(usize, usize)>)>,
    ) {
        let mut pairs = Vec::with_capacity(complex.pairs_cap());
        let mut crits = Vec::with_capacity(complex.crits_cap());
        let mut counter = 0;
        let mut smallest_height_so_far = None;

        while stack.len() < split_at {
            // was: while let Some(..) = stack.pop()
            let Some((pf, k, mut b)) = stack.pop() else {
                break;
            };
            match FilteredComplex::try_from(pf) {
                Ok(fc) => {
                    let height = fc.height();
                    counter += 1;
                    match &mut smallest_height_so_far {
                        Some((bh, _)) => {
                            if height < *bh {
                                smallest_height_so_far = Some((height, fc))
                            }
                        }
                        None => smallest_height_so_far = Some((height, fc)),
                    }

                    detailed_println!("Its height = {}", height);
                }
                Err(pf) => {
                    pf.all_pair_candidates(&mut pairs);
                    pf.all_crit_candidates(&mut crits);
                    detailed_println!(
                        "K = {:?}",
                        k.iter().map(|i| pf.cells()[*i]).collect::<Vec<_>>()
                    );
                    detailed_println!(
                        "B = {:?}",
                        b.iter()
                            .map(|(i, j)| [i, j].map(|i| pf.cells()[*i]))
                            .collect::<Vec<_>>()
                    );

                    detailed_println!(
                        "Pairs: {:?}",
                        pairs
                            .iter()
                            .map(|(i, j)| [i, j].map(|i| pf.cells()[pf.remaining()[*i]]))
                            .collect::<Vec<_>>()
                    );
                    detailed_println!(
                        "Crits: {:?}",
                        crits
                            .iter()
                            .map(|i| pf.cells()[pf.remaining()[*i]])
                            .collect::<Vec<_>>()
                    );

                    let beg = stack.len();
                    let mut p_counter = 0;
                    for pair in pairs
                        .iter()
                        .filter(|(p1, p2)| !b.contains(&(pf.real_idx(*p1), pf.real_idx(*p2))))
                        .rev()
                    {
                        let mut pf2 = pf.clone();
                        pf2.push_pair(*pair);
                        stack.push((pf2, k.clone(), b.clone()));
                        p_counter += 1;
                    }

                    b.extend(
                        pairs
                            .iter()
                            .map(|(i1, i2)| (pf.real_idx(*i1), pf.real_idx(*i2))),
                    );
                    for crit in crits.iter().rev() {
                        if pf.not_admissible(*crit, &k) {
                            continue;
                        }
                        let mut pf2 = pf.clone();
                        pf2.push_crit(*crit);
                        let mut k2 = k.clone();
                        k2.push(pf.real_idx(*crit));
                        stack.push((pf2, k2, b.clone()));
                    }

                    // this operation, along with calling rev() in two loops above
                    // effectively ensures that the computation of a prefix matches
                    // order of the last inserted elements. In other words, this makes
                    // prefixes generated in Pairs for-loop taken out of the stack before
                    // those generated in Crits for-loop.
                    stack[beg..].rotate_left(p_counter);

                    pairs.clear();
                    crits.clear();
                }
            }
        }
        (smallest_height_so_far, counter, stack) // return the leftover stack
    }
    fn merge<'a, E: Etiquette, F: Field>(
        a: (Option<(usize, FilteredComplex<'a, E, F>)>, u128),
        b: (Option<(usize, FilteredComplex<'a, E, F>)>, u128),
    ) -> (Option<(usize, FilteredComplex<'a, E, F>)>, u128) {
        let best = match (a.0, b.0) {
            (Some(x), Some(y)) => Some(if y.0 < x.0 { y } else { x }),
            (x, None) => x,
            (None, y) => y,
        };
        (best, a.1 + b.1)
    }

    pub fn dimsort_exhaustive<'a, E: Etiquette, F: Field>(
        complex: &'a Complex<E, F>,
    ) -> (usize, FilteredComplex<'a, E, F>, u128, Duration) {
        let mut crits = Vec::with_capacity(complex.crits_cap());
        let mut counter = 0;

        let mut stack = vec![PartialFilter::new(&complex)];
        let mut smallest_height_so_far = None;

        let t0 = Instant::now();
        while let Some(pf) = stack.pop() {
            debug_println!();
            debug_println!("Currently trying:\n{}", pf);
            debug_assert!(pf.assert_filter_condition());

            match FilteredComplex::try_from(pf) {
                Ok(fc) => {
                    let height = fc.height();
                    counter += 1;
                    match &mut smallest_height_so_far {
                        Some((bh, _)) => {
                            if height < *bh {
                                smallest_height_so_far = Some((height, fc))
                            }
                        }
                        None => smallest_height_so_far = Some((height, fc)),
                    }
                }
                Err(pf) => {
                    pf.all_crit_candidates(&mut crits);
                    debug_println!("\tCrits: {:?}", crits);
                    debug_println!(
                        "\tCrits: {}",
                        crits.iter().map(|ci| pf.cells()[pf.remaining()[*ci]]).fold(
                            String::new(),
                            |mut string, c| {
                                string.push_str(&format!("{}, ", c));
                                string
                            }
                        )
                    );
                    for &crit in crits.iter().rev() {
                        let mut pf2 = pf.clone();
                        pf2.push_crit(crit);
                        stack.push(pf2)
                    }
                    crits.clear();
                }
            }
        }

        smallest_height_so_far
            .map(|(h, pf)| (h, pf, counter, Instant::now().duration_since(t0)))
            .unwrap()
    }
}
