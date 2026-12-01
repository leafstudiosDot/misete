#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ease {
    Linear,
    EaseInCubic,
    EaseOutCubic,
    EaseInOutCubic,
    EaseOutBack,
}

impl Ease {
    /// Calculates the eased progress of an animation.
    ///
    /// Input is clamped between 0.0 and 1.0.
    pub fn sample(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);

        match self {
            Self::Linear => t,

            Self::EaseInCubic => t.powi(3),

            Self::EaseOutCubic => 1.0 - (1.0 - t).powi(3),

            Self::EaseInOutCubic => {
                if t < 0.5 {
                    4.0 * t.powi(3)
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }

            Self::EaseOutBack => {
                let c1 = 1.70158;
                let c3 = c1 + 1.0;

                1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
            }
        }
    }
}

/// Linearly interpolates between two values.
pub fn lerp(from: f32, to: f32, progress: f32) -> f32 {
    from + (to - from) * progress.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_starts_and_ends_correctly() {
        assert_eq!(Ease::EaseOutCubic.sample(0.0), 0.0);
        assert_eq!(Ease::EaseOutCubic.sample(1.0), 1.0);
    }

    #[test]
    fn interpolation_works() {
        assert_eq!(lerp(0.0, 100.0, 0.5), 50.0);
    }

    #[test]
    fn progress_is_clamped() {
        assert_eq!(Ease::Linear.sample(-1.0), 0.0);
        assert_eq!(Ease::Linear.sample(2.0), 1.0);
    }
}
