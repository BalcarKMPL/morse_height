use std::time::{Duration, Instant};

use debug_print::debug_println;

use crate::{algebra::field::Field, complex::{Complex, FilteredComplex, PartialFilter}, helper_types::Etiquette};

pub struct Searcher;

impl Searcher {
    pub fn new_coupled_exhaustive<'a, E: Etiquette, F: Field>(complex: &'a Complex<E, F>, searching_cap: usize) -> (usize, FilteredComplex<'a, E, F>, u128, Duration) {
        let mut pairs = Vec::with_capacity(complex.pairs_cap());
        let mut crits = Vec::with_capacity(complex.crits_cap());
        let mut counter = 0;

        let mut stack = vec![(PartialFilter::new(&complex), vec![], vec![])];
        let mut smallest_height_so_far = None;

        let t0 = Instant::now();
        while let Some((pf, k, mut b)) = stack.pop() {
            debug_println!();
            debug_println!("Currently trying:\n{}", pf);
            debug_assert!(pf.assert_filter_condition());

            match FilteredComplex::try_from(pf) {
                Ok(fc) => {
                    let height = fc.depth_poset_height();
                    counter += 1;
                    match &mut smallest_height_so_far {
                        Some((bh, _)) => {
                            if height < *bh {
                                smallest_height_so_far = Some((height, fc))
                            }
                        },
                        None => smallest_height_so_far = Some((height, fc)),
                    }

                    if smallest_height_so_far.as_ref().is_some_and(|(h, _)| *h <= searching_cap) {
                        return smallest_height_so_far.map(|(h, pf)| (h, pf, counter, Instant::now().duration_since(t0))).unwrap();
                    }
                },
                Err(pf) => {
                    pf.all_pair_candidates(&mut pairs);
                    pf.all_crit_candidates(&mut crits);

                    for pair in pairs.iter().filter(|p| !b.contains(*p)).rev() {
                        if pf.not_admissible(pair.0, &k) { continue; }
                        let mut pf2 = pf.clone();
                        pf2.push_pair(*pair);
                        stack.push((pf2, k.clone(), b.clone()));
                    }

                    b.extend(pairs.iter().map(|(i1, i2)| (pf.real_idx(*i1), pf.real_idx(*i2))));
                    for crit in crits.iter().rev() {
                        if pf.not_admissible(*crit, &k) { continue; }
                        let mut pf2 = pf.clone();
                        pf2.push_crit(*crit);
                        let mut k2 = k.clone();
                        k2.push(pf.real_idx(*crit));
                        stack.push((pf2, k2, b.clone()));
                    }

                    pairs.clear();
                    crits.clear();
                },
            }
        }

        smallest_height_so_far.map(|(h, pf)| (h, pf, counter, Instant::now().duration_since(t0))).unwrap()
    }

    pub fn dimsep_exhaustive<'a, E: Etiquette, F: Field>(complex: &'a Complex<E, F>, searching_cap: usize) -> (usize, FilteredComplex<'a, E, F>, u128, Duration) {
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
                    let height = fc.depth_poset_height();
                    counter += 1;
                    match &mut smallest_height_so_far {
                        Some((bh, _)) => {
                            if height < *bh {
                                smallest_height_so_far = Some((height, fc))
                            }
                        },
                        None => smallest_height_so_far = Some((height, fc)),
                    }

                    if smallest_height_so_far.as_ref().is_some_and(|(h, _)| *h <= searching_cap) {
                        return smallest_height_so_far.map(|(h, pf)| (h, pf, counter, Instant::now().duration_since(t0))).unwrap();
                    }
                },
                Err(pf) => {
                    pf.all_crit_candidates(&mut crits);
                    debug_println!("\tCrits: {:?}", crits);
                    debug_println!("\tCrits: {}", 
                        crits
                            .iter()
                            .map(|ci| 
                                pf.cells()[pf.remaining()[*ci]]
                            )
                            .fold(String::new(), |mut string, c| {
                                string.push_str(&format!("{}, ", c));
                                string
                            })
                    );
                    for &crit in crits.iter().rev() {
                        let mut pf2 = pf.clone();
                        pf2.push_crit(crit);
                        stack.push(pf2)
                    }
                    crits.clear();
                },
            }
        }

        smallest_height_so_far.map(|(h, pf)| (h, pf, counter, Instant::now().duration_since(t0))).unwrap()
    }
}
