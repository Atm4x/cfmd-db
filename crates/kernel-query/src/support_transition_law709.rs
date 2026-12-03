use kernel_exact::{ExactInteger, ExactNatural};

use crate::exact_measure::exact_natural_difference;

/// Exact local action on retained nonnegative source multiplicities.
/// The caller must authenticate both input supports and their delta first;
/// equality of materialized result rows is not such authentication.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SupportLaw709 {
    Distinct,
    BagDifference,
    AntiJoin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SupportTransition709 {
    law: SupportLaw709,
    before_inputs: (ExactNatural, ExactNatural),
    after_inputs: (ExactNatural, ExactNatural),
    pub(crate) before: ExactNatural,
    pub(crate) after: ExactNatural,
    pub(crate) effect: ExactInteger,
}

impl SupportTransition709 {
    /// Composes two certified local actions only when the exact intermediate
    /// *retained input supports* coincide. Equal outputs do not suffice.
    #[must_use]
    pub(crate) fn compose(&self, next: &Self) -> Option<Self> {
        if self.law != next.law || self.after_inputs != next.before_inputs {
            return None;
        }
        self.law.transition(
            &self.before_inputs.0,
            &self.before_inputs.1,
            &next.after_inputs.0,
            &next.after_inputs.1,
        )
    }
}

impl SupportLaw709 {
    #[must_use]
    pub(crate) fn output_mass(self, left: &ExactNatural, right: &ExactNatural) -> ExactNatural {
        match self {
            Self::Distinct => {
                if left.is_zero() {
                    ExactNatural::zero()
                } else {
                    ExactNatural::one()
                }
            }
            Self::BagDifference => {
                let mut count = left.clone();
                if !count.checked_sub_assign(right) {
                    ExactNatural::zero()
                } else {
                    count
                }
            }
            Self::AntiJoin => {
                if right.is_zero() {
                    left.clone()
                } else {
                    ExactNatural::zero()
                }
            }
        }
    }

    /// The output action is derived from the *retained input supports* at both
    /// ends of a source transition, not from independently queried output rows.
    #[must_use]
    pub(crate) fn transition(
        self,
        before_left: &ExactNatural,
        before_right: &ExactNatural,
        after_left: &ExactNatural,
        after_right: &ExactNatural,
    ) -> Option<SupportTransition709> {
        if matches!(self, Self::Distinct) && (!before_right.is_zero() || !after_right.is_zero()) {
            return None;
        }
        let before = self.output_mass(before_left, before_right);
        let after = self.output_mass(after_left, after_right);
        let effect = exact_natural_difference(&after, &before);
        Some(SupportTransition709 {
            law: self,
            before_inputs: (before_left.clone(), before_right.clone()),
            after_inputs: (after_left.clone(), after_right.clone()),
            before,
            after,
            effect,
        })
    }

    /// This is the support-crossing law for a set-valued projection.
    #[must_use]
    pub(crate) fn is_visible(self, count: &ExactNatural) -> bool {
        debug_assert!(matches!(self, Self::Distinct));
        !count.is_zero()
    }

    /// Whether an anti-join blocker is absent at this input revision.
    #[must_use]
    pub(crate) fn is_unblocked(self, blocker_mass: &ExactNatural) -> bool {
        debug_assert!(matches!(self, Self::AntiJoin));
        blocker_mass.is_zero()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cont709_nonmonotone_support_action_exhaustive_small_masses() {
        for law in [
            SupportLaw709::Distinct,
            SupportLaw709::BagDifference,
            SupportLaw709::AntiJoin,
        ] {
            for l0 in 0..=5_u64 {
                for r0 in 0..=if law == SupportLaw709::Distinct { 0 } else { 5 } {
                    for l1 in 0..=5_u64 {
                        for r1 in 0..=if law == SupportLaw709::Distinct { 0 } else { 5 } {
                            let (before_left, before_right, after_left, after_right) = (
                                ExactNatural::from_u64(l0),
                                ExactNatural::from_u64(r0),
                                ExactNatural::from_u64(l1),
                                ExactNatural::from_u64(r1),
                            );
                            let action = law
                                .transition(&before_left, &before_right, &after_left, &after_right)
                                .expect("typed operator arity and input supports");
                            let oracle = |l: u64, r: u64| match law {
                                SupportLaw709::Distinct => u128::from(l != 0),
                                SupportLaw709::BagDifference => u128::from(l.saturating_sub(r)),
                                SupportLaw709::AntiJoin => {
                                    if r == 0 {
                                        u128::from(l)
                                    } else {
                                        0
                                    }
                                }
                            };
                            let before = oracle(l0, r0);
                            let after = oracle(l1, r1);
                            assert_eq!(action.before, ExactNatural::from_u128(before));
                            assert_eq!(action.after, ExactNatural::from_u128(after));
                            assert_eq!(
                                action.effect,
                                exact_natural_difference(
                                    &ExactNatural::from_u128(after),
                                    &ExactNatural::from_u128(before),
                                )
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn cont709_nonmonotone_history_is_not_output_state_injective() {
        let zero = ExactNatural::zero();
        let one = ExactNatural::one();
        let two = ExactNatural::from_u64(2);
        let difference = SupportLaw709::BagDifference;
        assert_eq!(difference.output_mass(&one, &two), zero);
        assert_eq!(difference.output_mass(&zero, &one), zero);
        assert_ne!((one.clone(), two.clone()), (zero.clone(), one.clone()));
        let unblock = SupportLaw709::AntiJoin
            .transition(&two, &one, &two, &zero)
            .unwrap();
        assert_eq!(unblock.before, zero);
        assert_eq!(unblock.after, two);
        let masked = SupportLaw709::AntiJoin
            .transition(&two, &one, &zero, &one)
            .unwrap();
        assert!(masked.effect.is_zero());
        assert_ne!(masked.after, unblock.after);
        let present = SupportLaw709::Distinct
            .transition(&two, &zero, &one, &zero)
            .unwrap();
        assert!(present.effect.is_zero());
        let absent = SupportLaw709::Distinct
            .transition(&one, &zero, &zero, &zero)
            .unwrap();
        assert!(
            SupportLaw709::Distinct
                .transition(&one, &one, &zero, &zero)
                .is_none()
        );
        assert_eq!(absent.effect, ExactInteger::from_i64(-1));
    }

    #[test]
    fn cont709_composition_requires_exact_hidden_support_not_equal_rows() {
        let n = ExactNatural::from_u64;
        for law in [
            SupportLaw709::Distinct,
            SupportLaw709::BagDifference,
            SupportLaw709::AntiJoin,
        ] {
            let r = if law == SupportLaw709::Distinct {
                n(0)
            } else {
                n(2)
            };
            let first = law.transition(&n(3), &r, &n(2), &r).unwrap();
            let second = law.transition(&n(2), &r, &n(4), &n(0)).unwrap();
            let together = first.compose(&second).unwrap();
            let direct = law.transition(&n(3), &r, &n(4), &n(0)).unwrap();
            assert_eq!(together, direct);
            let mut telescoping = first.effect.clone();
            telescoping.add_assign(&second.effect);
            assert_eq!(together.effect, telescoping);
            let wrong_intermediate = law.transition(&n(1), &n(0), &n(4), &n(0)).unwrap();
            assert!(first.compose(&wrong_intermediate).is_none());
            let other_law = SupportLaw709::AntiJoin
                .transition(&n(2), &r, &n(4), &n(0))
                .unwrap();
            assert!(first.compose(&other_law).is_none() || law == SupportLaw709::AntiJoin);
        }
        let hidden_first = SupportLaw709::BagDifference
            .transition(&n(1), &n(3), &n(2), &n(3))
            .unwrap();
        let hidden_other = SupportLaw709::BagDifference
            .transition(&n(7), &n(8), &n(9), &n(10))
            .unwrap();
        assert_eq!(hidden_first.after, hidden_other.before);
        assert!(hidden_first.compose(&hidden_other).is_none());
    }

    #[test]
    fn cont709_exact_support_actions_cross_u64_limbs() {
        let high = ExactNatural::from_shifted_u64(1, 129);
        let mut high_plus_one = high.clone();
        high_plus_one.add_assign(&ExactNatural::one());
        let action = SupportLaw709::BagDifference
            .transition(
                &high,
                &ExactNatural::one(),
                &high_plus_one,
                &ExactNatural::one(),
            )
            .unwrap();
        assert_eq!(action.effect, ExactInteger::from_i64(1));
        let blocked = SupportLaw709::AntiJoin
            .transition(
                &high,
                &ExactNatural::zero(),
                &high_plus_one,
                &ExactNatural::one(),
            )
            .unwrap();
        assert_eq!(blocked.after, ExactNatural::zero());
        assert!(blocked.effect.is_negative());
        assert_eq!(blocked.effect.magnitude(), &high);
    }
}
