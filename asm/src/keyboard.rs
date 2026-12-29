use crate::{MemoryError, NUM_KEYS};

#[derive(Debug, PartialEq)]
pub struct Keyboard {
    pressed: [bool; NUM_KEYS],
}

impl Keyboard {
    pub fn new() -> Self {
        Self {
            pressed: [false; NUM_KEYS],
        }
    }

    fn check_bounds(&self, key: usize) -> Result<(), MemoryError> {
        match key < NUM_KEYS {
            false => Err(MemoryError::OutOfBounds(key)),
            true => Ok(()),
        }
    }

    pub fn is_pressed(&self, key: usize) -> Result<bool, MemoryError> {
        self.check_bounds(key)?;

        Ok(self.pressed[key])
    }

    pub fn set_key_state(&mut self, key: usize, pressed: bool) -> Result<(), MemoryError> {
        self.check_bounds(key)?;

        self.pressed[key] = pressed;

        Ok(())
    }
}
