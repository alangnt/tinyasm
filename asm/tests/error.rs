use tinyasm::{MEMORY_SIZE, MemoryError};

#[test]
fn display_memory_error_out_of_bounds() {
    let error = MemoryError::OutOfBounds(MEMORY_SIZE);
    assert_eq!(error.to_string(), "index out of bounds at address 0x1000");
}
