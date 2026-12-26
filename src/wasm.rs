//! Plain C exports, so the page needs no binding generator.

use crate::{model::*, plan::*};

static mut OUT: [f64; 256] = [0.0; 256];

#[no_mangle]
pub extern "C" fn out_ptr() -> *const f64 {
    &raw const OUT as *const f64
}

/// Writes rows of [single 1, single 2, bilingual, hang-up 1, hang-up 2].
/// Returns the number of rows, or -1 when the solver declines.
#[no_mangle]
pub extern "C" fn plans(calls1: f64, calls2: f64, aht1: f64, aht2: f64, patience: f64, target: f64, max_b: u32) -> i32 {
    let d = Demand::from_hourly([calls1, calls2], [aht1, aht2], patience);
    let Ok(plans) = frontier(&d, target, max_b.min(50) as u16) else { return -1 };
    // SAFETY: wasm runs this module on one thread, and 51 rows of 5 fit in OUT.
    let out = unsafe { &mut *(&raw mut OUT) };
    for (row, p) in out.chunks_exact_mut(5).zip(&plans) {
        row.copy_from_slice(&[
            p.staff.single[0] as f64,
            p.staff.single[1] as f64,
            p.staff.bilingual as f64,
            p.abandoned[0],
            p.abandoned[1],
        ]);
    }
    plans.len() as i32
}
