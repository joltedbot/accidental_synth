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
