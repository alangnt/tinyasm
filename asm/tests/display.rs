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
    assert_eq!(display.is_pixel_set(2, 3), true);
}

#[test]
fn set_pixel_wraps_around() {
    let mut display = Display::new();

    let screen_width: isize = SCREEN_WIDTH as isize;
    let screen_height: isize = SCREEN_HEIGHT as isize;

    display.set_pixel(screen_width + 1, screen_height + 2, true);
    assert_eq!(display.is_pixel_set(1, 2), true);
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
    assert_eq!(
        display.is_pixel_set(SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1),
        true
    );
}

#[test]
fn draw_sprite_without_collision() {}

#[test]
fn draw_sprite_with_collision() {}
