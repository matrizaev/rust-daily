#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Usd,
    Eur,
    Gbp,
}

impl Currency {
    pub fn code(self) -> &'static str {
        match self {
            Self::Usd => "USD",
            Self::Eur => "EUR",
            Self::Gbp => "GBP",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    amount: u64,
    currency: Currency,
}

impl Money {
    pub fn new(amount: u64, currency: Currency) -> Self {
        Self { amount, currency }
    }

    pub fn amount(&self) -> u64 {
        self.amount
    }

    pub fn currency(&self) -> Currency {
        self.currency
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoneyAddError {
    CurrencyMismatch { left: Currency, right: Currency },
    AmountOverflow,
}

impl Money {
    pub fn checked_add(self, rhs: Self) -> Result<Self, MoneyAddError> {
        if self.currency != rhs.currency {
            return Err(MoneyAddError::CurrencyMismatch {
                left: self.currency,
                right: rhs.currency,
            });
        }

        let amount = self
            .amount
            .checked_add(rhs.amount)
            .ok_or(MoneyAddError::AmountOverflow)?;

        Ok(Self {
            amount,
            currency: self.currency,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoneyParseError {
    Empty,
    InvalidDigits,
    TooManyDecimalPlaces,
    AmountOverflow,
}

pub fn decimal_parts(value: &str) -> Result<(u64, u64), MoneyParseError> {
    if value.is_empty() {
        return Err(MoneyParseError::Empty);
    }
    let (major, minor) = value.split_once('.').unwrap_or((value, "00"));
    if minor.len() > 2 {
        return Err(MoneyParseError::TooManyDecimalPlaces);
    }
    if major.is_empty() || minor.is_empty()
        || !major.bytes().chain(minor.bytes()).all(|b| b.is_ascii_digit()) {
        return Err(MoneyParseError::InvalidDigits);
    }
    let whole = major.parse().map_err(|_| MoneyParseError::AmountOverflow)?;
    let cents: u64 = minor.parse().map_err(|_| MoneyParseError::InvalidDigits)?;
    Ok((whole, if minor.len() == 1 { cents * 10 } else { cents }))
}

impl TryFrom<&str> for Money {
    type Error = MoneyParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let (major, minor) = decimal_parts(value)?;
        let amount = major.checked_mul(100)
            .and_then(|base| base.checked_add(minor))
            .ok_or(MoneyParseError::AmountOverflow)?;
        Ok(Self::new(amount, Currency::Usd))
    }
}

impl std::fmt::Display for Money {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let symbol = match self.currency {
            Currency::Usd => "$",
            Currency::Eur => "€",
            Currency::Gbp => "£",
        };
        let major = self.amount / 100;
        let minor = self.amount % 100;

        write!(f, "{symbol}{major}.{minor:02}")
    }
}

/// A bounded percentage from 0 through 100.
///
/// ```
/// use rust_daily_lesson::Percentage;
///
/// let percentage = Percentage::try_from(75)?;
/// assert_eq!(percentage.value(), 75);
/// # Ok::<(), rust_daily_lesson::PercentageError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Percentage(u8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PercentageError {
    OutOfRange,
}

impl Percentage {
    pub fn value(self) -> u8 {
        self.0
    }
}

impl TryFrom<u16> for Percentage {
    type Error = PercentageError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value > 100 {
            return Err(PercentageError::OutOfRange);
        }

        Ok(Self(value as u8))
    }
}

impl std::fmt::Display for Percentage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}%", self.0)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    macro_rules! percentage_cases {
        ($test_name:ident, { $($name:ident: $input:expr => $expected:expr),+ $(,)? }) => {
            #[test]
            fn $test_name() {
                let cases = [$( (stringify!($name), $input, $expected), )+];

                for (name, input, expected) in cases {
                    let actual = Percentage::try_from(input).map(Percentage::value);
                    assert_eq!(actual, expected, "case failed: {name}");
                }
            }
        };
    }

    percentage_cases!(named_examples, {
        zero: 0 => Ok(0),
        middle: 50 => Ok(50),
        maximum: 100 => Ok(100),
        too_large: 101 => Err(PercentageError::OutOfRange),
        above_range: 150 => Err(PercentageError::OutOfRange),
        far_above_range: 1_000 => Err(PercentageError::OutOfRange),
    });

    #[test]
    fn formats_percentages() {
        for (input, expected) in [(0, "0%"), (50, "50%"), (100, "100%")] {
            let percentage = Percentage::try_from(input).expect("case is in range");
            assert_eq!(percentage.to_string(), expected);
        }
    }

    proptest! {
        #[test]
        fn accepts_every_value_in_range(input in 0u16..=100) {
            let percentage = Percentage::try_from(input).expect("generated value is in range");
            prop_assert_eq!(percentage.value(), input as u8);
        }

        #[test]
        fn rejects_every_value_above_range(input in 101u16..=u16::MAX) {
            prop_assert_eq!(
                Percentage::try_from(input),
                Err(PercentageError::OutOfRange)
            );
        }
    }
}

impl Money {
    pub fn discount(self, rate: Percentage) -> Self {
        let rate = u64::from(rate.value());
        Self::new((self.amount / 100) * rate + (self.amount % 100) * rate / 100, self.currency)
    }
}

#[cfg(test)]
#[test]
fn maximum_discount_preserves_currency() {
    let price = Money::new(u64::MAX, Currency::Eur);
    let full = Percentage::try_from(100).unwrap();
    assert_eq!(price.discount(full), price);
}
