use tinyasm::{Display, SCREEN_HEIGHT, SCREEN_WIDTH};

#[test]
fn screen_starts_cleared() {
    let display = Display::new();

    for row in 0..SCREEN_HEIGHT {
        for col in 0..SCREEN_WIDTH {
            assert_eq!(display.is_pixel_set(col, row), false);
        }
    }
}

#[test]
fn set_and_check_pixel() {
    let mut display = Display::new();

    display.set_pixel(2, 3, true);
    assert!(display.is_pixel_set(2, 3));
}

#[test]
fn set_pixel_wraps_around() {
    let mut display = Display::new();

    let screen_width: isize = SCREEN_WIDTH as isize;
    let screen_height: isize = SCREEN_HEIGHT as isize;

    display.set_pixel(screen_width + 1, screen_height + 2, true);
    assert!(display.is_pixel_set(1, 2));
}

#[test]
fn clear_resets_all_pixels() {
    let mut display = Display::new();

    display.set_pixel(2, 3, true);
    assert_eq!(display.is_pixel_set(2, 3), true);

    display.clear();

    for row in 0..SCREEN_HEIGHT {
        for col in 0..SCREEN_WIDTH {
            assert_eq!(display.is_pixel_set(col, row), false);
        }
    }
}

#[test]
fn set_pixel_wraps_negative_coordinates() {
    let mut display = Display::new();

    display.set_pixel(-1, -1, true);
    assert!(display.is_pixel_set(SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1));
}

#[test]
fn draw_sprite_without_collision() {
    let mut display = Display::new();
    let sprite: Vec<u8> = vec![0b11110000, 0b00001111];

    let collision: bool = display.draw_sprite(0, 0, &sprite);

    assert!(!collision);
    assert!(display.is_pixel_set(0, 0));
    assert!(display.is_pixel_set(7, 1));
}

#[test]
fn draw_sprite_with_collision() {
    let mut display = Display::new();
    let sprite: Vec<u8> = vec![0b11110000, 0b00001111];

    let _ = display.draw_sprite(0, 0, &sprite);
    let collision: bool = display.draw_sprite(0, 0, &sprite);

    assert!(collision);
    assert!(!display.is_pixel_set(0, 0));
}

#[test]
fn draw_sprite_overlapping_no_shared_pixels() {
    let mut display = Display::new();

    let first_sprite: Vec<u8> = vec![0b11110000];
    let second_sprite: Vec<u8> = vec![0b00001111];

    let _ = display.draw_sprite(0, 0, &first_sprite);
    let collision: bool = display.draw_sprite(0, 0, &second_sprite);

    assert!(!collision);
    assert!(display.is_pixel_set(0, 0));
    assert!(display.is_pixel_set(7, 0));
}

#[test]
fn draw_sprite_starting_off_screen() {
    let mut display = Display::new();

    let sprite: Vec<u8> = vec![0b11110000];

    let collision: bool = display.draw_sprite(SCREEN_WIDTH, SCREEN_HEIGHT, &sprite);

    assert!(!collision);
    assert!(display.is_pixel_set(SCREEN_WIDTH, 0));
    assert!(display.is_pixel_set(0, 0));
    assert!(display.is_pixel_set(1, 0));
    assert!(display.is_pixel_set(2, 0));
}
