use tinyasm::Timer;

#[test]
fn delay_timer_decreases() {
    let mut timer = Timer::new();

    timer.set_delay(5);

    for _ in 0..4 {
        timer.tick_60hz();
    }

    assert_eq!(timer.delay(), 1);
}

#[test]
fn delay_timer_stops_at_zero() {
    let mut timer = Timer::new();

    timer.set_delay(5);

    for _ in 0..50 {
        timer.tick_60hz();
    }

    assert_eq!(timer.delay(), 0);
}

#[test]
fn sound_timer_decrements_and_triggers_beep() {
    let mut timer = Timer::new();

    timer.set_sound(3);

    assert!(timer.beep());

    timer.tick_60hz();
    assert!(timer.beep());

    timer.tick_60hz();
    timer.tick_60hz();
    assert!(!timer.beep());
}

#[test]
fn setting_values_works() {
    let mut timer = Timer::new();

    timer.set_delay(120);
    timer.set_sound(60);

    assert_eq!(timer.delay(), 120);
    assert_eq!(timer.sound(), 60);
    assert!(timer.beep());
}
