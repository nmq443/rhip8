use sdl3::audio::{AudioCallback, AudioStream};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub struct SquareWave {
    pub phase_inc: f32,
    pub phase: f32,
    pub volume: f32,
    pub buffer: Vec<f32>,
    pub buzzer_flag: Arc<AtomicBool>,
}

impl AudioCallback<f32> for SquareWave {
    fn callback(&mut self, stream: &mut AudioStream, requested: i32) {
        self.buffer.clear();
        let buzzer_flag = self.buzzer_flag.load(std::sync::atomic::Ordering::Relaxed);
        for _ in 0..(requested / 4) {
            if buzzer_flag {
                self.buffer.push(if self.phase < 0.5 {
                    self.volume
                } else {
                    -self.volume
                });
                self.phase = self.phase + self.phase_inc;
                if self.phase >= 1.0 {
                    self.phase -= 1.0;
                }
            } else {
                self.buffer.push(0f32);
            }
        }
        let _ = stream.put_data_f32(&self.buffer);
    }
}
