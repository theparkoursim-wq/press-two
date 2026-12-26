//! Exact steady state of the two-language call center, as a Markov chain.
//!
//! A state is (single-language agents busy per language, bilingual agents busy per
//! language, callers waiting per language). Only reachable states are built, then
//! the balance equations are solved by Gauss-Seidel.

use crate::model::*;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default)]
struct Mix(u64);
impl Hasher for Mix {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(b as u64);
        }
    }
    fn write_u64(&mut self, x: u64) {
        let h = (self.0 ^ x).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = h ^ (h >> 32);
    }
}

#[derive(Clone, Copy)]
struct State {
    single: [u16; 2],
    dual: [u16; 2],
    queue: [u16; 2],
}

impl State {
    /// Agents fit in 8 bits and queues in 16, enforced by `solve`.
    fn key(&self) -> u64 {
        (self.single[0] as u64)
            | (self.single[1] as u64) << 8
            | (self.dual[0] as u64) << 16
            | (self.dual[1] as u64) << 24
            | (self.queue[0] as u64) << 32
            | (self.queue[1] as u64) << 48
    }
}

/// With equal handle times it does not matter which language a bilingual agent is
/// speaking, so all of them are counted in one slot. That shrinks the chain a lot.
fn slot(d: &Demand, class: usize) -> usize {
    if d.service[0] == d.service[1] { 0 } else { class }
}

fn transitions(s: State, d: &Demand, staff: &Staff, cap: u16, mut emit: impl FnMut(State, f64)) {
    for c in 0..2 {
        if d.arrival[c] > 0.0 {
            let mut t = s;
            if s.single[c] < staff.single[c] {
                t.single[c] += 1;
                emit(t, d.arrival[c]);
            } else if s.dual[0] + s.dual[1] < staff.bilingual {
                t.dual[slot(d, c)] += 1;
                emit(t, d.arrival[c]);
            } else if s.queue[c] < cap {
                t.queue[c] += 1;
                emit(t, d.arrival[c]);
            }
        }
        if s.queue[c] > 0 && d.hangup[c] > 0.0 {
            let mut t = s;
            t.queue[c] -= 1;
            emit(t, d.hangup[c] * s.queue[c] as f64);
        }
        if s.single[c] > 0 {
            let mut t = s;
            if s.queue[c] > 0 {
                t.queue[c] -= 1;
            } else {
                t.single[c] -= 1;
            }
            emit(t, d.service[c] * s.single[c] as f64);
        }
        if s.dual[c] > 0 {
            let rate = d.service[c] * s.dual[c] as f64;
            let mut freed = s;
            freed.dual[c] -= 1;
            let take = |k: usize| {
                let mut t = freed;
                t.queue[k] -= 1;
                t.dual[slot(d, k)] += 1;
                t
            };
            match pick(d.policy, s.queue) {
                Pick::None => emit(freed, rate),
                Pick::One(k) => emit(take(k), rate),
                Pick::Either => {
                    emit(take(0), rate / 2.0);
                    emit(take(1), rate / 2.0);
                }
            }
        }
    }
}

pub(crate) enum Pick {
    None,
    One(usize),
    Either,
}

pub(crate) fn pick(policy: Policy, queue: [u16; 2]) -> Pick {
    match (queue[0], queue[1]) {
        (0, 0) => Pick::None,
        (_, 0) => Pick::One(0),
        (0, _) => Pick::One(1),
        (a, b) => match policy {
            Policy::SecondFirst => Pick::One(1),
            Policy::LongestQueue if a > b => Pick::One(0),
            Policy::LongestQueue if b > a => Pick::One(1),
            Policy::LongestQueue => Pick::Either,
        },
    }
}

/// Reasons the exact solver declines a problem instead of returning a bad number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Over 255 agents in a group, or more states than `MAX_STATES`.
    TooLarge,
    /// The queue does not settle within the largest buffer tried.
    Unstable,
    /// Gauss-Seidel did not reach tolerance.
    NotConverged,
}

pub const MAX_STATES: usize = 1_500_000;
const TRUNCATION: f64 = 1e-8;

/// Solve, growing the queue buffer until the mass at its edge is negligible.
pub fn solve(d: &Demand, staff: &Staff) -> Result<Exact, Refusal> {
    let mut cap = 16;
    loop {
        let r = solve_capped(d, staff, cap)?;
        if r.truncated < TRUNCATION {
            return Ok(r);
        }
        if cap >= 1024 {
            return Err(Refusal::Unstable);
        }
        cap *= 2;
    }
}

pub fn solve_capped(d: &Demand, staff: &Staff, cap: u16) -> Result<Exact, Refusal> {
    if staff.single[0] > 255 || staff.single[1] > 255 || staff.bilingual > 255 {
        return Err(Refusal::TooLarge);
    }
    let mut index: HashMap<u64, u32, BuildHasherDefault<Mix>> = HashMap::default();
    let start = State { single: [0; 2], dual: [0; 2], queue: [0; 2] };
    let mut states = vec![start];
    index.insert(start.key(), 0);
    let mut edges: Vec<(u32, u32, f64)> = Vec::new();
    let mut out: Vec<f64> = Vec::new();
    let mut i = 0;
    while i < states.len() {
        let mut total = 0.0;
        transitions(states[i], d, staff, cap, |t, rate| {
            let j = *index.entry(t.key()).or_insert_with(|| {
                states_push(&mut states, t)
            });
            if j as usize != i {
                edges.push((j, i as u32, rate));
                total += rate;
            }
        });
        out.push(total);
        if states.len() > MAX_STATES {
            return Err(Refusal::TooLarge);
        }
        i += 1;
    }

    // Incoming edges grouped by target state.
    let n = states.len();
    let mut offset = vec![0usize; n + 1];
    for e in &edges {
        offset[e.0 as usize + 1] += 1;
    }
    for k in 0..n {
        offset[k + 1] += offset[k];
    }
    let mut cursor = offset.clone();
    let mut from = vec![0u32; edges.len()];
    let mut rate = vec![0f64; edges.len()];
    for &(to, src, r) in &edges {
        let at = &mut cursor[to as usize];
        from[*at] = src;
        rate[*at] = r;
        *at += 1;
    }
    drop(edges);

    let mut p = vec![1.0 / n as f64; n];
    let mut sweeps = 0;
    let mut settled = n == 1;
    while !settled {
        let mut change = 0.0;
        // Alternate direction: information travels both up and down the queue.
        let mut relax = |k: usize| {
            let inflow: f64 =
                (offset[k]..offset[k + 1]).map(|e| p[from[e] as usize] * rate[e]).sum();
            let new = inflow / out[k];
            change += (new - p[k]).abs();
            p[k] = new;
        };
        if sweeps % 2 == 0 {
            (0..n).rev().for_each(&mut relax);
        } else {
            (0..n).for_each(&mut relax);
        }
        let sum: f64 = p.iter().sum();
        p.iter_mut().for_each(|x| *x /= sum);
        sweeps += 1;
        settled = change / sum < 1e-11;
        if sweeps > 50_000 {
            return Err(Refusal::NotConverged);
        }
    }

    let mut r = Exact { states: n, sweeps, ..Default::default() };
    let mut busy = [0.0; 3];
    for (s, &q) in states.iter().zip(&p) {
        for c in 0..2 {
            r.class[c].mean_wait += q * s.queue[c] as f64;
            if s.single[c] == staff.single[c] && s.dual[0] + s.dual[1] == staff.bilingual {
                r.class[c].delayed += q;
            }
            busy[c] += q * s.single[c] as f64;
        }
        busy[2] += q * (s.dual[0] + s.dual[1]) as f64;
        if s.queue[0] == cap || s.queue[1] == cap {
            r.truncated += q;
        }
    }
    for c in 0..2 {
        if d.arrival[c] > 0.0 {
            // Hang-up flow over arrivals, then Little's law on the queue.
            r.class[c].abandoned = d.hangup[c] * r.class[c].mean_wait / d.arrival[c];
            r.class[c].mean_wait /= d.arrival[c];
        }
    }
    let size = [staff.single[0], staff.single[1], staff.bilingual];
    for g in 0..3 {
        r.occupancy[g] = if size[g] > 0 { busy[g] / size[g] as f64 } else { 0.0 };
    }
    Ok(r)
}

fn states_push(states: &mut Vec<State>, t: State) -> u32 {
    states.push(t);
    (states.len() - 1) as u32
}

/// Hang-up fraction for one language served only by its own agents (Erlang A).
/// Computed as a birth-death chain, without truncation error worth reporting.
pub fn erlang_a_abandonment(arrival: f64, service: f64, hangup: f64, agents: u32) -> f64 {
    if arrival <= 0.0 {
        return 0.0;
    }
    assert!(hangup > 0.0, "Erlang A needs finite patience");
    let (mut p, mut sum, mut waiting) = (1.0f64, 1.0f64, 0.0f64);
    for k in 1u32.. {
        let idle_queue = k <= agents;
        let death = if idle_queue {
            k as f64 * service
        } else {
            agents as f64 * service + (k - agents) as f64 * hangup
        };
        p *= arrival / death;
        sum += p;
        if !idle_queue {
            waiting += p * (k - agents) as f64;
        }
        if sum > 1e200 {
            p /= 1e200;
            waiting /= 1e200;
            sum /= 1e200;
        }
        if !idle_queue && death > arrival && p < sum * 1e-17 {
            break;
        }
    }
    hangup * (waiting / sum) / arrival
}

/// Classic Erlang C: probability that a caller waits, with infinite patience.
pub fn erlang_c(load: f64, agents: u32) -> f64 {
    let mut b = 1.0;
    for k in 1..=agents {
        b = load * b / (k as f64 + load * b);
    }
    let rho = load / agents as f64;
    b / (1.0 - rho * (1.0 - b))
}
