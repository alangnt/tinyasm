use crate::{MemoryError, NUM_KEYS};

#[derive(Debug, PartialEq)]
pub struct Keyboard {
    last_pressed_key: Option<usize>,
    pressed: [bool; NUM_KEYS],
}

impl Keyboard {
    pub fn new() -> Self {
        Self {
            last_pressed_key: None,
            pressed: [false; NUM_KEYS],
        }
    }

    fn check_bounds(&self, key: usize) -> Result<(), MemoryError> {
        match key < NUM_KEYS {
            false => Err(MemoryError::OutOfBounds(key)),
            true => Ok(()),
        }
    }

    fn clear_last_pressed(&mut self) {
        self.last_pressed_key = None
    }

    pub fn last_pressed(&self) -> Option<usize> {
        self.last_pressed_key
    }

    pub fn is_pressed(&self, key: usize) -> Result<bool, MemoryError> {
        self.check_bounds(key)?;

        Ok(self.pressed[key])
    }

    pub fn set_key_state(&mut self, key: usize, pressed: bool) -> Result<(), MemoryError> {
        self.check_bounds(key)?;

        self.pressed[key] = pressed;

        if pressed {
            self.last_pressed_key = Some(key);
        } else {
            self.clear_last_pressed();
        }

        Ok(())
    }
}
