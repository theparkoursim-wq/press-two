# press-two

**How many single-language agents is one bilingual agent worth?** A bilingual call center staffing calculator with an exact answer.

[**Open the calculator**](https://theparkoursim-wq.github.io/press-two/) (press 1 for English, 2 for Spanish)

![The smallest team for 0 to 6 bilingual agents](docs/screenshot.png)

Take a floor with 60 English and 15 Spanish calls an hour, five-minute calls, and callers who hang up after about two minutes on hold. To lose no more than 5% of callers in either language:

| Bilingual agents | English only | Spanish only | People needed |
|---:|---:|---:|---:|
| 0 | 8 | 4 | 12 |
| 1 | 7 | 3 | 11 |
| 2 | 6 | 2 | 10 |
| 3 to 6 | | | 10 |

The first two bilingual agents each replace two people. The next four save nobody. You need a couple of bilingual agents, not a bilingual floor.

That is one scenario. The answer moves with your volume, so put in your own numbers.

## Why this exists

Erlang calculators handle one queue. If you run two languages, they tell you to size each team separately, which overstaffs, or to pool everyone, which assumes the whole floor is bilingual. Tools that do handle mixed skills, such as [Callcenter Simulator](https://github.com/A-Herzog/Callcenter-Simulator), are full simulation suites and cover far more than this. press-two answers one question, in the browser, without simulation noise.

## Use it from Rust

No dependencies.

```rust
use press_two::{model::Demand, plan::{exchange_rate, frontier}};

// Calls per hour, handle time in seconds, patience in seconds.
let demand = Demand::from_hourly([60.0, 15.0], [300.0, 300.0], 120.0);
let plans = frontier(&demand, 0.05, 2).unwrap();

assert_eq!(plans[0].staff.total(), 12);
assert_eq!(plans[2].staff.total(), 10);
assert_eq!(exchange_rate(&plans, 1), 2.0);
```

`exact::solve` gives hang-ups, delays, waits and occupancy for a team you choose. `sim::simulate` adds service level (for example, answered within 20 seconds) with a 99% margin.

## How it works

The floor is a continuous-time Markov chain. Its state is how many agents of each kind are busy and how many callers are waiting in each language. press-two builds every reachable state, solves the balance equations by Gauss-Seidel, and grows the queue limit until the probability of reaching it is below 10⁻⁸.

Routing is fixed: a caller goes to a free single-language agent first, then to a free bilingual agent. A bilingual agent who finishes a call takes from the longer line.

The tests check it five ways:

- no bilingual agents and endless patience gives Erlang C
- no bilingual agents gives Erlang A
- an all-bilingual floor gives one pooled Erlang C queue
- a separately written event simulation agrees within its margin
- the team search matches brute force on small floors

## What it leaves out

- Volume is steady. Size each interval of the day on its own.
- Call lengths and patience are exponentially distributed.
- Bilingual agents are as fast as everyone else.
- No breaks, absences or callbacks. Add your own margin.
- The team search assumes that adding an agent never makes either language worse off.
- "Replaces" counts heads. It says nothing about the quality of being helped in your own language.

## Prior work

The math is not new. D. A. Stanford and W. K. Grassmann solved a closely related model in [*The bilingual server system*](https://www.iaorifors.com/paper/10922), INFOR 31(4), 1993. For the wider field, see Gans, Koole and Mandelbaum, [*Telephone call centers: tutorial, review, and research prospects*](https://aviman.technion.ac.il/files/References/Gans-Koole-Mandelbaum-CCReview.pdf), 2003.

## Build

```sh
cargo test --release
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/press_two.wasm docs/
python -m http.server -d docs
```

MIT license. Built with Claude Code.
