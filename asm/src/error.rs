use std::fmt;

#[derive(Debug, PartialEq)]
pub enum MemoryError {
    OutOfBounds(usize),
}

impl fmt::Display for MemoryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self {
            MemoryError::OutOfBounds(address) => {
                write!(f, "index out of bounds at address {:#06X}", address)
            }
        }
    }
}
