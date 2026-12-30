use crate::{AccountId, Ledger, Money, TransferCommand};

impl Money {
    pub(super) fn checked_add(self, rhs: Self) -> Option<Self> {
        self.cents().checked_add(rhs.cents()).map(Self::from_cents)
    }

    pub(super) fn checked_sub(self, rhs: Self) -> Option<Self> {
        self.cents().checked_sub(rhs.cents()).map(Self::from_cents)
    }
}

/// The state-dependent reasons a validated command cannot be prepared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferRejection {
    SourceNotFound,
    DestinationNotFound,
    InsufficientFunds,
    DestinationOverflow,
}

/// Everything a transfer needs once current ledger state has been resolved.
///
/// This is a plan, not a permission: it records which accounts are involved and
/// which balances they should hold afterwards, but nothing here can reach the
/// ledger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreparedTransfer {
    pub(super) source: AccountId,
    pub(super) destination: AccountId,
    pub(super) amount: Money,
    pub(super) source_after: Money,
    pub(super) destination_after: Money,
}

impl Ledger {
    /// Borrow the source and the destination at the same time without `unsafe`
    /// code or interior mutability.
    pub(super) fn account_pair_mut(
        &mut self,
        source: AccountId,
        destination: AccountId,
    ) -> Option<(&mut crate::account::Account, &mut crate::account::Account)> {
        if source == destination {
            return None;
        }

        let source_index = self
            .accounts
            .iter()
            .position(|account| account.id == source)?;
        let destination_index = self
            .accounts
            .iter()
            .position(|account| account.id == destination)?;

        if source_index < destination_index {
            let (before_destination, from_destination) =
                self.accounts.split_at_mut(destination_index);
            let source = before_destination.get_mut(source_index)?;
            let destination = from_destination.first_mut()?;
            Some((source, destination))
        } else {
            let (before_source, from_source) = self.accounts.split_at_mut(source_index);
            let destination = before_source.get_mut(destination_index)?;
            let source = from_source.first_mut()?;
            Some((source, destination))
        }
    }


    /// Resolve every state-dependent failure before anything is mutated.
    pub fn prepare_transfer(
        &self,
        command: TransferCommand,
    ) -> Result<PreparedTransfer, TransferRejection> {
        let amount = command.amount();

        let source_balance = self
            .balance(command.source())
            .ok_or(TransferRejection::SourceNotFound)?;
        let destination_balance = self
            .balance(command.destination())
            .ok_or(TransferRejection::DestinationNotFound)?;

        let source_after = source_balance
            .checked_sub(amount)
            .ok_or(TransferRejection::InsufficientFunds)?;
        let destination_after = destination_balance
            .checked_add(amount)
            .ok_or(TransferRejection::DestinationOverflow)?;

        Ok(PreparedTransfer {
            source: command.source(),
            destination: command.destination(),
            amount,
            source_after,
            destination_after,
        })
    }
}

#[cfg(test)]
#[test]
fn balance_limits() {
    let zero = Money::from_cents(0);
    let one = Money::from_cents(1);
    let max = Money::from_cents(u64::MAX);
    assert_eq!(zero.checked_sub(one), None);
    assert_eq!(max.checked_add(one), None);
    assert_eq!(one.checked_sub(one), Some(zero));
    assert_eq!(zero.checked_add(one), Some(one));
}

#[cfg(test)]
#[test]
fn both_account_orders() {
    let a = AccountId::new(1);
    let b = AccountId::new(2);
    let mut ledger = Ledger::try_new([(a, Money::from_cents(3)), (b, Money::from_cents(4))]).unwrap();
    for (from, to) in [(a, b), (b, a)] {
        let (left, right) = ledger.account_pair_mut(from, to).unwrap();
        assert_eq!((left.id, right.id), (from, to));
    }
    assert!(ledger.account_pair_mut(a, a).is_none());
    assert!(ledger.account_pair_mut(a, AccountId::new(3)).is_none());
}
