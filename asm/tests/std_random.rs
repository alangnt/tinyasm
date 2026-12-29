use tinyasm::{RandomGenerator, StdRandom};

#[test]
fn next_always_within_mask() {
    let mut rng = StdRandom::new(1234);
    let mask: u8 = 0x0F;

    for _ in 0..100 {
        assert!(rng.next(mask) <= mask);
    }
}

#[test]
fn re_seed_produces_different_results() {
    let mut first_rng = StdRandom::new(1234);
    let mut second_rng = StdRandom::new(4321);
    let mask: u8 = 0x0FF;

    assert_ne!(first_rng.next(mask), second_rng.next(mask));
}

#[test]
fn deterministic_results_with_same_seed() {
    let mut first_rng = StdRandom::new(567);
    let mut second_rng = StdRandom::new(567);
    let mask: u8 = 0x0FF;

    for _ in 0..100 {
        assert_eq!(first_rng.next(mask), second_rng.next(mask));
    }
}
