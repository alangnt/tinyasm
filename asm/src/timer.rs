#[derive(Debug, PartialEq)]
pub struct Timer {
    delay: usize,
    sound: usize,
}

impl Timer {
    pub fn new() -> Self {
        Self { delay: 0, sound: 0 }
    }

    pub fn delay(&self) -> usize {
        self.delay
    }

    pub fn sound(&self) -> usize {
        self.sound
    }

    pub fn set_delay(&mut self, delay: usize) {
        self.delay = delay;
    }

    pub fn set_sound(&mut self, sound: usize) {
        self.sound = sound;
    }

    pub fn tick_60hz(&mut self) {
        // Use saturating_sub so it stays at 0 and never panics
        self.delay = self.delay.saturating_sub(1);
        self.sound = self.sound.saturating_sub(1);
    }

    pub fn beep(&self) -> bool {
        self.sound > 0
    }
}
