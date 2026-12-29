use tinyasm::{PcgRandom, RandomGenerator};

#[test]
fn next_always_within_mask() {
    let rng = PcgRandom::new(1234);
    let mask: u8 = 0x0F;

    for i in 0..100 {
        assert!(rng.next(mask) <= mask);
    }
}

#[test]
fn re_seed_produces_different_results() {
    let first_rng = PcgRandom::new(1234);
    let second_rng = PcgRandom::new(4321);
    let mask: u8 = 0x0FF;

    assert_ne!(first_rng.next(mask), second_rng.next(mask));
}

#[test]
fn deterministic_results_with_same_seed() {
    let first_rng = PcgRandom::new(567);
    let second_rng = PcgRandom::new(567);
    let mask: u8 = 0x0FF;

    for i in 0..100 {
        assert_eq!(first_rng.next(mask), second_rng.next(mask));
    }
}
