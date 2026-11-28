//! Frame-rate-independent scalar exponential smoothing.

/// Smoothly interpolates a scalar value toward a target using frame-rate-independent
/// exponential smoothing (`1.0 - (-dt * rate).exp()`).
#[derive(Debug, Clone, Copy)]
pub struct InterpolatedScalar {
    current: f64,
    target: f64,
    rate: f64,
    epsilon: f64,
}

impl InterpolatedScalar {
    /// Creates a settled [`InterpolatedScalar`] at `initial` with smoothing `rate`
    /// and snap threshold `epsilon`.
    pub const fn new(initial: f64, rate: f64, epsilon: f64) -> Self {
        Self {
            current: initial,
            target: initial,
            rate,
            epsilon,
        }
    }

    /// Sets a new target value to interpolate toward.
    pub fn set_target(&mut self, target: f64) {
        self.target = target;
    }

    /// Snaps both current and target values immediately to `value`.
    pub fn snap(&mut self, value: f64) {
        self.current = value;
        self.target = value;
    }

    /// Returns the current interpolated value.
    pub const fn current(&self) -> f64 {
        self.current
    }

    /// Returns the target value.
    pub const fn target(&self) -> f64 {
        self.target
    }

    /// Returns `true` when the scalar is within `epsilon` of its target.
    pub fn is_settled(&self) -> bool {
        (self.target - self.current).abs() <= self.epsilon
    }

    /// Advances the interpolation by `dt_secs`.
    ///
    /// Returns `true` if the value is still moving toward its target.
    pub fn step(&mut self, dt_secs: f64) -> bool {
        let diff = self.target - self.current;
        if diff.abs() > self.epsilon {
            let alpha = 1.0 - (-dt_secs * self.rate).exp();
            self.current += diff * alpha;
            true
        } else {
            self.current = self.target;
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolated_scalar_approaches_target_and_snaps() {
        let mut scalar = InterpolatedScalar::new(0.0, 14.0, 0.5);
        assert!(scalar.is_settled());

        scalar.set_target(100.0);
        assert!(!scalar.is_settled());
        assert!(scalar.step(1.0 / 60.0));
        assert!(scalar.current() > 0.0 && scalar.current() < 100.0);

        scalar.snap(100.0);
        assert_eq!(scalar.current(), 100.0);
        assert!(scalar.is_settled());
        assert!(!scalar.step(1.0 / 60.0));
    }
}
