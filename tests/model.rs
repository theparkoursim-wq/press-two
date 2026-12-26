use press_two::{exact::*, model::*, plan::*, sim::simulate};

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() < tol, "{a} vs {b}");
}
fn staff(a: u16, b: u16, c: u16) -> Staff {
    Staff { single: [a, b], bilingual: c }
}

#[test]
fn no_bilinguals_and_endless_patience_is_erlang_c() {
    let d = Demand::from_hourly([60.0, 24.0], [300.0, 300.0], f64::INFINITY);
    let r = solve(&d, &staff(7, 4, 0)).unwrap();
    for (c, n) in [(0, 7), (1, 4)] {
        let pw = erlang_c(d.load(c), n);
        close(r.class[c].delayed, pw, 1e-6);
        close(r.class[c].mean_wait, pw * 300.0 / (n as f64 - d.load(c)), 1e-2);
    }
}

#[test]
fn everyone_bilingual_is_one_pooled_team() {
    let d = Demand::from_hourly([60.0, 24.0], [300.0, 300.0], f64::INFINITY);
    let r = solve(&d, &staff(0, 0, 9)).unwrap();
    let pw = erlang_c(7.0, 9);
    close(r.class[0].delayed, pw, 1e-6);
    close(r.class[1].delayed, pw, 1e-6);
    let waiting = (0..2).map(|c| r.class[c].mean_wait * d.arrival[c]).sum::<f64>();
    close(waiting, pw * 7.0 / 2.0, 1e-4);
}

#[test]
fn separate_teams_match_erlang_a() {
    let d = Demand::from_hourly([90.0, 20.0], [280.0, 340.0], 120.0);
    let r = solve(&d, &staff(7, 3, 0)).unwrap();
    for (c, n) in [(0, 7), (1, 3)] {
        close(r.class[c].abandoned, erlang_a_abandonment(d.arrival[c], d.service[c], d.hangup[c], n), 1e-8);
    }
}

#[test]
fn carried_load_balances() {
    let d = Demand::from_hourly([90.0, 30.0], [280.0, 400.0], 150.0);
    let s = staff(6, 2, 3);
    let r = solve(&d, &s).unwrap();
    let busy = r.occupancy[0] * 6.0 + r.occupancy[1] * 2.0 + r.occupancy[2] * 3.0;
    let carried: f64 = (0..2).map(|c| d.load(c) * (1.0 - r.class[c].abandoned)).sum();
    close(busy, carried, 1e-6);
}

#[test]
fn simulation_agrees_for_both_policies() {
    for policy in [Policy::LongestQueue, Policy::SecondFirst] {
        let mut d = Demand::from_hourly([90.0, 30.0], [280.0, 400.0], 150.0);
        d.policy = policy;
        let s = staff(5, 2, 3);
        let e = solve(&d, &s).unwrap();
        let m = simulate(&d, &s, 20.0, 1000.0, 40, 7);
        for c in 0..2 {
            // 99% margins, widened by half: eight comparisons are made with a fixed seed.
            close(m[c].abandoned.mean, e.class[c].abandoned, m[c].abandoned.margin * 1.5);
            close(m[c].mean_wait.mean, e.class[c].mean_wait, m[c].mean_wait.margin * 1.5);
            assert!(m[c].abandoned.margin < 0.004, "interval too wide to be a check");
        }
    }
}

#[test]
fn staircase_search_matches_brute_force() {
    for (calls, aht) in [([40.0, 12.0], [300.0, 300.0]), ([30.0, 30.0], [240.0, 420.0]), ([70.0, 6.0], [200.0, 260.0])] {
        let d = Demand::from_hourly(calls, aht, 120.0);
        let plans = frontier(&d, 0.05, 4).unwrap();
        let base = plans[0].staff.single;
        for (b, p) in plans.iter().enumerate().skip(1) {
            let mut best = u32::MAX;
            for n1 in 0..=base[0] + 1 {
                for n2 in 0..=base[1] + 1 {
                    let s = staff(n1, n2, b as u16);
                    if s.total() < best && meets(&d, &s, 0.05).unwrap().is_some() {
                        best = s.total();
                    }
                }
            }
            assert_eq!(p.staff.total(), best, "{calls:?} b={b}");
        }
    }
}

#[test]
fn merging_equal_handle_times_changes_nothing() {
    // A hair of difference forces the full chain; the answer must not move.
    let s = staff(5, 2, 3);
    let merged = solve(&Demand::from_hourly([90.0, 30.0], [300.0, 300.0], 150.0), &s).unwrap();
    let full = solve(&Demand::from_hourly([90.0, 30.0], [300.0, 300.0 + 1e-9], 150.0), &s).unwrap();
    assert!(full.states > merged.states);
    for c in 0..2 {
        close(merged.class[c].abandoned, full.class[c].abandoned, 1e-8);
    }
}
