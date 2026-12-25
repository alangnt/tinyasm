use tinyasm::{DEFAULT_CHAR_SET, MEMORY_SIZE, Memory};

#[test]
fn ctor_creates_clear_memory() {
    let memory = Memory::new();

    for index in 0..DEFAULT_CHAR_SET.len() {
        assert_eq!(memory.read_byte(index), DEFAULT_CHAR_SET[index]);
    }

    for index in DEFAULT_CHAR_SET.len()..usize::from(MEMORY_SIZE) {
        assert_eq!(memory.read_byte(index), 0);
    }
}

#[test]
fn write_and_read_bytes() {
    let mut memory = Memory::new();

    let address: usize = 0x599;
    let byte: u8 = 0xAB;

    memory.write_byte(address, byte);
    assert_eq!(memory.read_byte(address), byte);
}

#[test]
fn read_two_bytes() {}

#[test]
#[should_panic]
fn out_of_bounds_access_throws() {
    let mut memory = Memory::new();

    let byte: u8 = 0xAB;

    memory.write_byte(MEMORY_SIZE, byte);
}

#[test]
fn read_two_bytes_at_last_address_throws() {}
