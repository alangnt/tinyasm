use tinyasm::{Keyboard, MemoryError, NUM_KEYS};

#[test]
fn initialized_with_no_key_pressed() {
    let keyboard = Keyboard::new();

    for key in 0..NUM_KEYS {
        assert_eq!(keyboard.is_pressed(key), Ok(false));
    }
}

#[test]
fn press_keys_and_check_state() {
    let mut keyboard = Keyboard::new();

    for key in 0..NUM_KEYS {
        let result = keyboard.set_key_state(key, true);
        assert_eq!(result, Ok(()));
        assert_eq!(keyboard.is_pressed(key), Ok(true));

        let result = keyboard.set_key_state(key, false);
        assert_eq!(result, Ok(()));
        assert_eq!(keyboard.is_pressed(key), Ok(false));
    }
}

#[test]
fn out_of_range_key_throws() {
    let mut keyboard = Keyboard::new();

    let result = keyboard.set_key_state(NUM_KEYS, true);
    assert_eq!(result, Err(MemoryError::OutOfBounds(NUM_KEYS)));
    assert_eq!(
        keyboard.is_pressed(NUM_KEYS),
        Err(MemoryError::OutOfBounds(NUM_KEYS))
    );
}
