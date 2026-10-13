#[derive(Debug, Default)]
pub(crate) struct EdgeDetector {
    pub(crate) is_above_threshold: bool,
    pub(crate) threshold: f32,
    pub(crate) hysteresis: f32,
}

impl EdgeDetector {
    pub(crate) fn process(&mut self, x: f32) -> bool {
        if !self.is_above_threshold && x > self.threshold + self.hysteresis {
            self.is_above_threshold = true;
            return true;
        }
        if self.is_above_threshold && x < self.threshold - self.hysteresis {
            self.is_above_threshold = false;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detector(threshold: f32, hysteresis: f32) -> EdgeDetector {
        EdgeDetector {
            is_above_threshold: false,
            threshold,
            hysteresis,
        }
    }

    #[test]
    fn test_rising_edge_triggers_once() {
        let mut detector = detector(0.0, 0.1);

        assert!(detector.process(0.5), "First crossing should trigger");
        assert!(!detector.process(0.6), "Staying high must not re-trigger");
        assert!(!detector.process(0.5), "Staying high must not re-trigger");
    }

    #[test]
    fn test_value_inside_hysteresis_band_does_not_trigger() {
        let mut detector = detector(0.0, 0.1);

        assert!(
            !detector.process(0.1),
            "Value equal to upper bound is not above it"
        );
        assert!(!detector.process(0.05));
        assert!(!detector.is_above_threshold);
    }

    #[test]
    fn test_falling_inside_hysteresis_band_does_not_rearm() {
        let mut detector = detector(0.0, 0.1);
        assert!(detector.process(0.5));

        assert!(!detector.process(0.0), "Inside the band should not re-arm");
        assert!(detector.is_above_threshold);
        assert!(!detector.process(0.5), "Not re-armed, so no new trigger");
    }

    #[test]
    fn test_rearms_below_lower_bound_and_triggers_again() {
        let mut detector = detector(0.0, 0.1);
        assert!(detector.process(0.5));

        assert!(
            !detector.process(-0.5),
            "Falling edge itself never triggers"
        );
        assert!(!detector.is_above_threshold);
        assert!(
            detector.process(0.5),
            "Should trigger on the next rising edge"
        );
    }

    #[test]
    fn test_non_zero_threshold() {
        let mut detector = detector(0.5, 0.05);

        assert!(!detector.process(0.54));
        assert!(detector.process(0.56));
    }
}
