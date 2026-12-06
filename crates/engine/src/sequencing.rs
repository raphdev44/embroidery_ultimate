//! Ordonnancement du plan de points (spec technique §5), porté de
//! `sources/engine/sequencing.py`.
//!
//! 1. regroupement par couleur dans l'ordre de première apparition ;
//! 2. plus proche voisin dans chaque groupe ;
//! 3. 2-opt borné (50 passes sans amélioration, au moins 3 nœuds) ;
//! 4. entre deux objets : écart <= 2 mm -> point RUN, au-delà -> JUMP.

use crate::geometry::distance;
use crate::model::{Point, Stitch, StitchObject, StitchType};

pub const JUMP_THRESHOLD_MM: f64 = 2.0;
pub const TWO_OPT_NO_IMPROVE_LIMIT: usize = 50;
pub const TWO_OPT_MIN_NODES: usize = 3;

/// Longueur totale des connecteurs entre objets, dans l'ordre fourni.
pub fn route_cost(objects: &[StitchObject]) -> f64 {
    let mut cost = 0.0;
    let mut prev: Option<Point> = None;
    for obj in objects {
        if let Some(p) = prev {
            cost += distance(p, obj.entry());
        }
        prev = Some(obj.exit());
    }
    cost
}

fn nearest_neighbor(objects: &[StitchObject]) -> Vec<usize> {
    let mut remaining: Vec<usize> = (1..objects.len()).collect();
    let mut order = vec![0usize];
    let mut prev = objects[0].exit();
    while !remaining.is_empty() {
        let mut best: Option<(f64, usize)> = None;
        for &i in &remaining {
            let d = distance(prev, objects[i].entry());
            let better = match best {
                None => true,
                Some((bd, bi)) => d < bd || (d == bd && i < bi),
            };
            if better {
                best = Some((d, i));
            }
        }
        let (_, next) = best.expect("remaining non vide");
        order.push(next);
        remaining.retain(|&i| i != next);
        prev = objects[next].exit();
    }
    order
}

fn order_cost(order: &[usize], objects: &[StitchObject]) -> f64 {
    let mut cost = 0.0;
    let mut prev: Option<Point> = None;
    for &i in order {
        if let Some(p) = prev {
            cost += distance(p, objects[i].entry());
        }
        prev = Some(objects[i].exit());
    }
    cost
}

/// 2-opt borné : uniquement les inversions qui raccourcissent le trajet.
fn two_opt(order: Vec<usize>, objects: &[StitchObject]) -> Vec<usize> {
    if order.len() < TWO_OPT_MIN_NODES {
        return order;
    }

    let mut best = order;
    let mut best_cost = order_cost(&best, objects);
    let mut no_improve = 0usize;

    while no_improve < TWO_OPT_NO_IMPROVE_LIMIT {
        let mut improved = false;
        'outer: for i in 1..best.len().saturating_sub(1) {
            for j in i + 1..best.len() {
                let mut candidate = Vec::with_capacity(best.len());
                candidate.extend_from_slice(&best[..i]);
                candidate.extend(best[i..=j].iter().rev());
                candidate.extend_from_slice(&best[j + 1..]);
                let cost = order_cost(&candidate, objects);
                if cost + 1e-9 < best_cost {
                    best = candidate;
                    best_cost = cost;
                    improved = true;
                    break 'outer;
                }
            }
        }
        if improved {
            no_improve = 0;
        } else {
            no_improve += 1;
        }
    }
    best
}

fn group_by_color(objects: &[StitchObject]) -> Vec<Vec<usize>> {
    let mut color_order: Vec<u32> = Vec::new();
    let mut groups: Vec<(u32, Vec<usize>)> = Vec::new();
    for (i, obj) in objects.iter().enumerate() {
        match groups.iter_mut().find(|(c, _)| *c == obj.color_index) {
            Some((_, list)) => list.push(i),
            None => {
                color_order.push(obj.color_index);
                groups.push((obj.color_index, vec![i]));
            }
        }
    }
    groups.into_iter().map(|(_, list)| list).collect()
}

/// Indices des objets regroupés par couleur puis ordonnés (voisin + 2-opt).
pub fn order_indices(objects: &[StitchObject], optimize: bool) -> Vec<usize> {
    let mut ordered = Vec::with_capacity(objects.len());
    for group in group_by_color(objects) {
        if optimize {
            let group_objects: Vec<StitchObject> =
                group.iter().map(|&i| objects[i].clone()).collect();
            let local = two_opt(nearest_neighbor(&group_objects), &group_objects);
            ordered.extend(local.into_iter().map(|k| group[k]));
        } else {
            ordered.extend(group);
        }
    }
    ordered
}

/// Regroupe par couleur puis ordonne chaque groupe.
pub fn order_objects(objects: &[StitchObject], optimize: bool) -> Vec<StitchObject> {
    order_indices(objects, optimize)
        .into_iter()
        .map(|i| objects[i].clone())
        .collect()
}

/// Produit la séquence plate de points avec connecteurs RUN / JUMP.
pub fn sequence_objects(
    objects: &[StitchObject],
    jump_threshold: f64,
    optimize: bool,
) -> Vec<Stitch> {
    if objects.is_empty() {
        return Vec::new();
    }

    let ordered = order_objects(objects, optimize);
    sequence_ordered(&ordered, jump_threshold)
}

/// Ajoute les connecteurs entre objets **déjà ordonnés** (aucun regroupement).
///
/// Utilisé par l'affectation bitmap, qui impose l'ordre par passes
/// satin → fill → contour à l'intérieur de chaque couleur.
pub fn sequence_ordered(objects: &[StitchObject], jump_threshold: f64) -> Vec<Stitch> {
    if objects.is_empty() {
        return Vec::new();
    }
    let mut result: Vec<Stitch> = Vec::new();
    let mut prev_color: Option<u32> = None;
    let mut prev_exit: Option<Point> = None;

    for obj in objects {
        if Some(obj.color_index) != prev_color {
            prev_color = Some(obj.color_index);
            prev_exit = None;
        }

        if let Some(p) = prev_exit {
            let gap = distance(p, obj.entry());
            if gap > 1e-9 {
                if gap > jump_threshold {
                    result.push(Stitch {
                        x: obj.entry().0,
                        y: obj.entry().1,
                        length: gap,
                        jump: gap,
                        stitch_type: StitchType::Jump,
                        color_index: obj.color_index,
                        ..Stitch::default()
                    });
                } else {
                    result.push(Stitch {
                        x: obj.entry().0,
                        y: obj.entry().1,
                        length: gap,
                        stitch_type: StitchType::Run,
                        color_index: obj.color_index,
                        ..Stitch::default()
                    });
                }
            }
        }

        result.extend(obj.stitches.iter().cloned());
        prev_exit = Some(obj.exit());
    }

    result
}
