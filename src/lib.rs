#![doc = include_str!("../README.md")]
pub mod exact;
pub mod model;
pub mod plan;
pub mod sim;
#[cfg(target_arch = "wasm32")]
mod wasm;
