use crate::AccountId;
use std::num::NonZeroU64;

/// A transfer exactly as the caller supplied it.
///
/// A request can still describe work the domain must never execute: a transfer
/// to the same account or a transfer of nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferRequest {
    source: AccountId,
    destination: AccountId,
    amount_cents: u64,
}

impl TransferRequest {
    pub const fn new(source: AccountId, destination: AccountId, amount_cents: u64) -> Self {
        Self {
            source,
            destination,
            amount_cents,
        }
    }
}

/// The request-only reasons a transfer must not be executed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferRequestError {
    SameAccount,
    ZeroAmount,
}

impl TransferRequest {
    pub fn validate(&self) -> Result<NonZeroU64, TransferRequestError> {
        if self.source == self.destination {
            return Err(TransferRequestError::SameAccount);
        }
        NonZeroU64::new(self.amount_cents).ok_or(TransferRequestError::ZeroAmount)
    }
}
