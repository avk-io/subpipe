use std::sync::{Arc, Mutex};

use crate::playback::clock::PlaybackClock;
use crate::subtitle::buffer::SubtitleBuffer;
use crate::subtitle::model::Subtitle;
pub struct PlaybackSimulator {
    clock: PlaybackClock,
    buffer: Arc<Mutex<SubtitleBuffer>>,
}

impl PlaybackSimulator {
    pub fn new(buffer: Arc<Mutex<SubtitleBuffer>>) -> Self {
        Self {
            clock: PlaybackClock::new(),
            buffer,
        }
    }

   pub fn tick(&mut self, delta_ms: u64) -> Option<Subtitle> {
        self.clock.advance(delta_ms);

        let current_position = self.clock.position();

        let buffer = self.buffer.lock().unwrap();

        buffer.get_active(current_position)
    }

    pub fn position(&self)->u64{
        self.clock.position()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subtitle::model::Subtitle;

    #[test]
    fn test_playback_simulator() {
        let mut buffer = SubtitleBuffer::new();
        
        buffer.add(Subtitle {
            index: 1,
            start: 1000,
            end: 3000,
            text: String::from("Hello there"),
        });
        let buffer = Arc::new(Mutex::new(buffer));
        let mut simulator = PlaybackSimulator::new(buffer);

        // Advance to 2000ms — subtitle should be active
        let active = simulator.tick(2000);
        assert_eq!(active.unwrap().text, "Hello there");

        // Advance another 2000ms — now at 4000ms
        let active = simulator.tick(2000);
        assert!(active.is_none());
    }
}