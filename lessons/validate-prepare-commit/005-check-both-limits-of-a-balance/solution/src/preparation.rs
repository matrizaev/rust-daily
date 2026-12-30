use crate::Money;

impl Money {
    pub(super) fn checked_add(self, rhs: Self) -> Option<Self> {
        self.cents().checked_add(rhs.cents()).map(Self::from_cents)
    }

    pub(super) fn checked_sub(self, rhs: Self) -> Option<Self> {
        self.cents().checked_sub(rhs.cents()).map(Self::from_cents)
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
