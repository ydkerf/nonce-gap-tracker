//! Sequential nonce tracking per account.

use std::collections::BTreeMap;

/// A nonce jump observed while replaying a log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    /// Account the gap belongs to.
    pub address: String,
    /// Next nonce the tracker expected.
    pub expected: u64,
    /// Nonce that actually arrived.
    pub observed: u64,
}

impl Gap {
    /// Number of nonces skipped before `observed`.
    pub fn missing(&self) -> u64 {
        self.observed.saturating_sub(self.expected)
    }
}

/// Aggregated view of one account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountReport {
    pub address: String,
    pub highest: u64,
    pub gaps: Vec<Gap>,
    pub duplicates: u64,
}

#[derive(Debug, Default)]
struct AccountState {
    next: Option<u64>,
    highest: u64,
    gaps: Vec<Gap>,
    duplicates: u64,
}

impl AccountState {
    fn report(&self, address: &str) -> AccountReport {
        AccountReport {
            address: address.to_string(),
            highest: self.highest,
            gaps: self.gaps.clone(),
            duplicates: self.duplicates,
        }
    }
}

/// Replays nonces in file order and records where an account skipped ahead.
#[derive(Debug, Default)]
pub struct Tracker {
    accounts: BTreeMap<String, AccountState>,
}

impl Tracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feed one transaction. Returns a gap when this record jumps ahead.
    pub fn record(&mut self, address: &str, nonce: u64) -> Option<Gap> {
        let state = self.accounts.entry(address.to_string()).or_default();
        match state.next {
            None => {
                state.next = Some(nonce + 1);
                state.highest = nonce;
                None
            }
            Some(expected) if nonce == expected => {
                state.next = Some(expected + 1);
                state.highest = state.highest.max(nonce);
                None
            }
            Some(expected) if nonce > expected => {
                let gap = Gap {
                    address: address.to_string(),
                    expected,
                    observed: nonce,
                };
                state.next = Some(nonce + 1);
                state.highest = state.highest.max(nonce);
                state.gaps.push(gap.clone());
                Some(gap)
            }
            Some(_) => {
                state.duplicates += 1;
                None
            }
        }
    }

    /// Report for a single address, if it was ever seen.
    pub fn report(&self, address: &str) -> Option<AccountReport> {
        self.accounts.get(address).map(|state| state.report(address))
    }

    /// Reports for every address, ordered by address.
    pub fn reports(&self) -> Vec<AccountReport> {
        self.accounts
            .iter()
            .map(|(address, state)| state.report(address))
            .collect()
    }

    /// Total gaps across all accounts.
    pub fn gap_count(&self) -> usize {
        self.accounts.values().map(|state| state.gaps.len()).sum()
    }
}
