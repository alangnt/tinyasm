use tinyasm::{DEFAULT_CHAR_SET, MEMORY_SIZE, Memory, MemoryError};

#[test]
fn ctor_creates_clear_memory() {
    let memory = Memory::new();

    for index in 0..DEFAULT_CHAR_SET.len() {
        assert_eq!(memory.read_byte(index), Ok(DEFAULT_CHAR_SET[index]));
    }

    for index in DEFAULT_CHAR_SET.len()..usize::from(MEMORY_SIZE) {
        assert_eq!(memory.read_byte(index), Ok(0));
    }
}

#[test]
fn write_and_read_bytes() {
    let mut memory = Memory::new();

    let address: usize = 0x599;
    let byte: u8 = 0xAB;

    let result = memory.write_byte(address, byte);
    assert_eq!(result, Ok(()));

    assert_eq!(memory.read_byte(address), Ok(byte));
}

#[test]
fn read_two_bytes() {
    let mut memory = Memory::new();

    let address: usize = 0x599;

    let first_byte: u8 = 0x01;
    let second_byte: u8 = 0xAB;

    let result = memory.write_byte(address, first_byte);
    assert_eq!(result, Ok(()));

    let result = memory.write_byte(address + 1, second_byte);
    assert_eq!(result, Ok(()));

    assert_eq!(memory.read_two_bytes(address), Ok(0x01AB));
}

#[test]
fn write_at_last_address_throws() {
    let mut memory = Memory::new();

    let byte: u8 = 0xAB;

    let result = memory.write_byte(MEMORY_SIZE, byte);
    assert_eq!(result, Err(MemoryError::OutOfBounds(MEMORY_SIZE)))
}

#[test]
fn read_byte_at_memory_size_throws() {
    let memory = Memory::new();

    let result = memory.read_byte(MEMORY_SIZE);
    assert_eq!(result, Err(MemoryError::OutOfBounds(MEMORY_SIZE)))
}

#[test]
fn read_two_bytes_at_last_address_throws() {
    let memory = Memory::new();

    let result = memory.read_two_bytes(0xFFFF);
    assert_eq!(result, Err(MemoryError::OutOfBounds(0xFFFF)))
}
