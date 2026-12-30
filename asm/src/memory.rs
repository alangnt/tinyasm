use crate::MemoryError;

pub const MEMORY_SIZE: usize = 4096;
pub const START_ADDRESS: u16 = 0x200;

const CHAR_HEIGHT: usize = 5;
pub const NUM_KEYS: usize = 16;
pub const DEFAULT_CHAR_SET: [u8; CHAR_HEIGHT * NUM_KEYS] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

#[derive(Debug, PartialEq)]
pub struct Memory {
    bytes: [u8; MEMORY_SIZE],
}

impl Memory {
    pub fn new() -> Self {
        let mut bytes = [0x00_u8; MEMORY_SIZE];
        for index in 0..DEFAULT_CHAR_SET.len() {
            bytes[index] = DEFAULT_CHAR_SET[index];
        }

        Self { bytes }
    }

    fn check_bounds(&self, address: usize) -> Result<(), MemoryError> {
        match address < MEMORY_SIZE {
            false => Err(MemoryError::OutOfBounds(address)),
            true => Ok(()),
        }
    }

    pub fn subspan(&self, start: u16, span: u16) -> &[u8] {
        let start = usize::from(start).min(self.bytes.len());
        let end = (start + usize::from(span)).min(self.bytes.len());

        &self.bytes[start..end]
    }

    pub fn read_byte(&self, address: usize) -> Result<u8, MemoryError> {
        self.check_bounds(address)?;

        Ok(self.bytes[address])
    }

    // as opcode
    pub fn read_two_bytes(&self, address: usize) -> Result<u16, MemoryError> {
        self.check_bounds(address)?;
        self.check_bounds(address + 1)?;

        let opcode: u16 = u16::from_be_bytes([self.bytes[address], self.bytes[address + 1]]);

        Ok(opcode)
    }

    pub fn write_byte(&mut self, address: usize, byte: u8) -> Result<(), MemoryError> {
        self.check_bounds(address)?;

        self.bytes[address] = byte;
        Ok(())
    }
}
