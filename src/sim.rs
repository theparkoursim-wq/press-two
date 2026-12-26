//! Discrete-event simulation of the same floor, written independently of the exact
//! solver. It tracks each caller, so it can also report service level.

use crate::exact::{pick, Pick};
use crate::model::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

struct Rng(u64);
impl Rng {
    /// SplitMix64, mapped to (0, 1].
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 + f64::EPSILON / 2.0
    }
    fn exp(&mut self, rate: f64) -> f64 {
        if rate > 0.0 { -self.unit().ln() / rate } else { f64::INFINITY }
    }
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
struct Time(f64);
impl Eq for Time {}
impl Ord for Time {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&o.0)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Event {
    Arrive(usize),
    Finish { bilingual: bool, class: usize },
    HangUp { class: usize, caller: u64 },
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Estimate {
    pub mean: f64,
    /// Half-width of a 99% confidence interval.
    pub margin: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SimClass {
    pub abandoned: Estimate,
    pub mean_wait: Estimate,
    /// Fraction of all callers answered within the threshold.
    pub service_level: Estimate,
}

/// Run `reps` independent replications of `hours` each, after a warm-up of a tenth.
pub fn simulate(d: &Demand, s: &Staff, answer_within: f64, hours: f64, reps: u32, seed: u64) -> [SimClass; 2] {
    let runs: Vec<[[f64; 3]; 2]> = (0..reps)
        .map(|r| one_run(d, s, answer_within, hours * 3600.0, seed ^ (r as u64 + 1).wrapping_mul(0xD6E8_FEB8_6659_FD93)))
        .collect();
    let mut out = [SimClass::default(); 2];
    for (c, o) in out.iter_mut().enumerate() {
        let est = |m: usize| estimate(&runs.iter().map(|r| r[c][m]).collect::<Vec<_>>());
        *o = SimClass { abandoned: est(0), mean_wait: est(1), service_level: est(2) };
    }
    out
}

fn estimate(x: &[f64]) -> Estimate {
    let n = x.len() as f64;
    let mean = x.iter().sum::<f64>() / n;
    let var = x.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
    // Normal quantile: use 30 or more replications.
    Estimate { mean, margin: 2.576 * (var / n).sqrt() }
}

fn one_run(d: &Demand, s: &Staff, within: f64, horizon: f64, seed: u64) -> [[f64; 3]; 2] {
    let mut rng = Rng(seed);
    let warmup = horizon * 0.1;
    let mut heap: BinaryHeap<Reverse<(Time, Event)>> = BinaryHeap::new();
    for c in 0..2 {
        heap.push(Reverse((Time(rng.exp(d.arrival[c])), Event::Arrive(c))));
    }
    let mut free = s.single;
    let mut free_dual = s.bilingual;
    let mut queue: [VecDeque<(u64, f64)>; 2] = Default::default();
    let mut next_id = 0u64;
    // calls, hang-ups, total wait, answered in time
    let mut tally = [[0.0f64; 4]; 2];

    while let Some(Reverse((Time(now), event))) = heap.pop() {
        if now > horizon {
            break;
        }
        // A freed agent, if this event frees one: (is bilingual, language if not).
        let mut freed: Option<(bool, usize)> = None;
        match event {
            Event::Arrive(c) => {
                heap.push(Reverse((Time(now + rng.exp(d.arrival[c])), Event::Arrive(c))));
                let bilingual = free[c] == 0;
                if !bilingual || free_dual > 0 {
                    if bilingual { free_dual -= 1 } else { free[c] -= 1 }
                    if now > warmup {
                        tally[c][0] += 1.0;
                        tally[c][3] += 1.0;
                    }
                    heap.push(Reverse((Time(now + rng.exp(d.service[c])), Event::Finish { bilingual, class: c })));
                } else {
                    queue[c].push_back((next_id, now));
                    if d.hangup[c] > 0.0 {
                        heap.push(Reverse((Time(now + rng.exp(d.hangup[c])), Event::HangUp { class: c, caller: next_id })));
                    }
                    next_id += 1;
                }
            }
            Event::HangUp { class, caller } => {
                if let Ok(at) = queue[class].binary_search_by_key(&caller, |q| q.0) {
                    let (_, since) = queue[class].remove(at).unwrap();
                    if since > warmup {
                        tally[class][0] += 1.0;
                        tally[class][1] += 1.0;
                        tally[class][2] += now - since;
                    }
                }
            }
            Event::Finish { bilingual, class } => freed = Some((bilingual, class)),
        }
        if let Some((bilingual, class)) = freed {
            let next = if bilingual {
                match pick(d.policy, [queue[0].len() as u16, queue[1].len() as u16]) {
                    Pick::None => None,
                    Pick::One(k) => Some(k),
                    Pick::Either => Some((rng.unit() < 0.5) as usize),
                }
            } else {
                (!queue[class].is_empty()).then_some(class)
            };
            match next {
                Some(k) => {
                    let (_, since) = queue[k].pop_front().unwrap();
                    if since > warmup {
                        tally[k][0] += 1.0;
                        tally[k][2] += now - since;
                        if now - since <= within {
                            tally[k][3] += 1.0;
                        }
                    }
                    heap.push(Reverse((Time(now + rng.exp(d.service[k])), Event::Finish { bilingual, class: k })));
                }
                None if bilingual => free_dual += 1,
                None => free[class] += 1,
            }
        }
    }
    tally.map(|t| {
        let n = t[0].max(1.0);
        [t[1] / n, t[2] / n, t[3] / n]
    })
}
