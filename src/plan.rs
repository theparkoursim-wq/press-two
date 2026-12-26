//! Smallest teams that meet a hang-up target, for each number of bilingual agents.

use crate::exact::{erlang_a_abandonment, solve, Refusal};
use crate::model::*;

#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub staff: Staff,
    pub abandoned: [f64; 2],
}

/// Plan 0 is two separate teams; plan `b` uses exactly `b` bilingual agents.
pub fn frontier(d: &Demand, target: f64, max_bilingual: u16) -> Result<Vec<Plan>, Refusal> {
    let base = [separate(d, 0, target)?, separate(d, 1, target)?];
    let first = Staff { single: base, bilingual: 0 };
    let mut plans = vec![Plan { staff: first, abandoned: check(d, &first)? }];
    for b in 1..=max_bilingual {
        plans.push(smallest(d, target, b, base)?);
    }
    Ok(plans)
}

/// Single-language agents that `plans[b]` saves, per bilingual agent on it.
pub fn exchange_rate(plans: &[Plan], b: usize) -> f64 {
    let singles = |p: &Plan| (p.staff.single[0] + p.staff.single[1]) as f64;
    (singles(&plans[0]) - singles(&plans[b])) / b as f64
}

fn separate(d: &Demand, c: usize, target: f64) -> Result<u16, Refusal> {
    (0..=255u16)
        .find(|&n| erlang_a_abandonment(d.arrival[c], d.service[c], d.hangup[c], n as u32) <= target)
        .ok_or(Refusal::TooLarge)
}

fn check(d: &Demand, s: &Staff) -> Result<[f64; 2], Refusal> {
    if s.bilingual == 0 {
        let f = |c: usize| erlang_a_abandonment(d.arrival[c], d.service[c], d.hangup[c], s.single[c] as u32);
        return Ok([f(0), f(1)]);
    }
    let r = solve(d, s)?;
    Ok([r.class[0].abandoned, r.class[1].abandoned])
}

/// Agents can carry at most one erlang each. Teams below that cannot meet the target,
/// so they are rejected without solving anything.
fn possible(d: &Demand, s: &Staff, target: f64) -> bool {
    let need = [d.load(0) * (1.0 - target), d.load(1) * (1.0 - target)];
    let b = s.bilingual as f64;
    s.single[0] as f64 + b >= need[0]
        && s.single[1] as f64 + b >= need[1]
        && s.total() as f64 >= need[0] + need[1]
}

pub fn meets(d: &Demand, s: &Staff, target: f64) -> Result<Option<[f64; 2]>, Refusal> {
    if !possible(d, s, target) {
        return Ok(None);
    }
    let a = check(d, s)?;
    Ok((a[0] <= target && a[1] <= target).then_some(a))
}

/// Walk the edge of the feasible region: as language 1 loses an agent, language 2 can
/// only need the same number or more. Ties go to the lower combined hang-up rate.
fn smallest(d: &Demand, target: f64, b: u16, base: [u16; 2]) -> Result<Plan, Refusal> {
    let mut best: Option<Plan> = None;
    let mut n2 = 0u16;
    for n1 in (0..=base[0]).rev() {
        loop {
            let limit = best.map_or(base[0] + base[1], |p| p.staff.single[0] + p.staff.single[1]);
            if n1 + n2 > limit {
                break;
            }
            let staff = Staff { single: [n1, n2], bilingual: b };
            if let Some(abandoned) = meets(d, &staff, target)? {
                let score = |a: [f64; 2]| a[0] * d.arrival[0] + a[1] * d.arrival[1];
                let better = match best {
                    None => true,
                    Some(p) => {
                        staff.total() < p.staff.total() || score(abandoned) < score(p.abandoned)
                    }
                };
                if better {
                    best = Some(Plan { staff, abandoned });
                }
                break;
            }
            n2 += 1;
        }
    }
    // The separate teams plus b idle bilinguals always qualify, so a plan exists.
    best.ok_or(Refusal::NotConverged)
}
