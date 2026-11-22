pub struct PlaybackClock {
    position_ms: u64,
}

impl PlaybackClock {
    pub fn new() -> Self {
        Self {
            position_ms: 0,
        }
    }

    pub fn advance(&mut self, delta_ms: u64) {
        self.position_ms += delta_ms;
    }

    pub fn position(&self) -> u64 {
        self.position_ms
    }
}
