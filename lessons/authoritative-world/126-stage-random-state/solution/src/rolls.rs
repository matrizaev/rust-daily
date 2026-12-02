use crate::AttackRoll;

#[derive(Default, Clone, Copy)]
pub(crate) struct RollStream(pub(crate) u64);

impl RollStream {
    // Fixed generator for reproducible gameplay; not for security-sensitive randomness.
    pub(crate) fn next(&mut self) -> AttackRoll {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        if self.0 >> 62 == 3 {
            AttackRoll::Critical
        } else {
            AttackRoll::Normal
        }
    }
}
