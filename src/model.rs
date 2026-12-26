//! Shared inputs and outputs.

/// Which queue a bilingual agent takes from when both languages are waiting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    /// Take from the longer queue; a tie is a coin flip.
    LongestQueue,
    /// Take language 2 whenever anyone is waiting in it.
    SecondFirst,
}

/// Index 0 is language 1 (English in the docs), index 1 is language 2 (Spanish).
/// All rates are per second.
#[derive(Clone, Copy, Debug)]
pub struct Demand {
    pub arrival: [f64; 2],
    pub service: [f64; 2],
    /// Rate at which one waiting caller hangs up. Zero means infinite patience.
    pub hangup: [f64; 2],
    pub policy: Policy,
}

impl Demand {
    /// Build from the units people use on the floor: calls per hour and seconds.
    pub fn from_hourly(calls: [f64; 2], handle_secs: [f64; 2], patience_secs: f64) -> Self {
        let hangup = if patience_secs.is_finite() { 1.0 / patience_secs } else { 0.0 };
        Demand {
            arrival: [calls[0] / 3600.0, calls[1] / 3600.0],
            service: [1.0 / handle_secs[0], 1.0 / handle_secs[1]],
            hangup: [hangup; 2],
            policy: Policy::LongestQueue,
        }
    }

    /// Offered load in erlangs, per language.
    pub fn load(&self, class: usize) -> f64 {
        self.arrival[class] / self.service[class]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Staff {
    /// Agents who speak only language 1, and only language 2.
    pub single: [u16; 2],
    pub bilingual: u16,
}

impl Staff {
    pub fn total(&self) -> u32 {
        self.single[0] as u32 + self.single[1] as u32 + self.bilingual as u32
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ClassResult {
    /// Fraction of callers who hang up before an agent answers.
    pub abandoned: f64,
    /// Fraction of callers who cannot be answered immediately.
    pub delayed: f64,
    /// Mean time in queue over all callers, including those who hang up. Seconds.
    pub mean_wait: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Exact {
    pub class: [ClassResult; 2],
    /// Busy fraction of language 1 only, language 2 only, bilingual agents.
    pub occupancy: [f64; 3],
    pub states: usize,
    pub sweeps: usize,
    /// Probability that either queue sits at the truncation limit.
    pub truncated: f64,
}
