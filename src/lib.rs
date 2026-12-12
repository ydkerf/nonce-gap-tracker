//! Nonce gap tracking for account transaction logs.
//!
//! The crate replays newline-delimited JSON records, keeps the next expected
//! nonce per account, and reports jumps as gaps.

pub mod jsonl;
pub mod tracker;

pub use tracker::{AccountReport, Gap, Tracker};
