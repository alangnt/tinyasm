use std::fmt::{self, Display};

const MEMORY_SIZE: u16 = 4096;
const PROGRAM_START: u16 = 0x0200;

const CHARACTERS: [[u8; 5]; 16] = [
    [0xF0, 0x90, 0x90, 0x90, 0xF0], // 0
    [0x20, 0x60, 0x20, 0x20, 0x70], // 1
    [0xF0, 0x10, 0xF0, 0x80, 0xF0], // 2
    [0xF0, 0x10, 0xF0, 0x10, 0xF0], // 3
    [0x90, 0x90, 0xF0, 0x10, 0x10], // 4
    [0xF0, 0x80, 0xF0, 0x10, 0xF0], // 5
    [0xF0, 0x80, 0xF0, 0x90, 0xF0], // 6
    [0xF0, 0x10, 0x20, 0x40, 0x40], // 7
    [0xF0, 0x90, 0xF0, 0x90, 0xF0], // 8
    [0xF0, 0x90, 0xF0, 0x10, 0xF0], // 9
    [0xF0, 0x90, 0xF0, 0x90, 0x90], // A
    [0xE0, 0x90, 0xE0, 0x90, 0xE0], // B
    [0xF0, 0x80, 0x80, 0x80, 0xF0], // C
    [0xE0, 0x90, 0x90, 0x90, 0xE0], // D
    [0xF0, 0x80, 0xF0, 0x80, 0xF0], // E
    [0xF0, 0x80, 0xF0, 0x80, 0x80], // F
];

#[derive(Debug)]
struct Font {
    characters: [[u8; 5]; 16],
}

impl Font {
    pub fn new() -> Self {
        Self {
            characters: CHARACTERS,
        }
    }

    pub fn display_character(&self, character_index: usize) -> usize {
        match self.characters.get(character_index) {
            None => 1,
            Some(character) => {
                for byte in 0..5 {
                    for col in 0..8 {
                        if character[byte] & (0x80 >> col) != 0 {
                            print!("x");
                        } else {
                            print!(" ");
                        }
                    }

                    if byte != 5 {
                        print!("\n");
                    }
                }

                0
            }
        }
    }

    pub fn display_characters(&self, index_list: Vec<usize>) {
        for index in index_list {
            self.display_character(index);
        }
    }
}

#[derive(Debug, PartialEq)]
struct Screen {
    pixels: [[u8; 64]; 32],
}

impl Screen {
    pub fn new() -> Self {
        Self {
            pixels: [[0x00u8; 64]; 32],
        }
    }
}

impl Display for Screen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.pixels {
            for pixel in row {
                let _ = write!(f, "{}", if pixel == 0x01u8 { "x" } else { " " });
            }
            println!("");
        }
        Ok(())
    }
}

#[derive(Debug)]
struct Machine {
    font: Font,
    screen: Screen,
}

impl Machine {
    pub fn new() -> Self {
        Self {
            font: Font::new(),
            screen: Screen::new(),
        }
    }
}

fn main() {
    let machine = Machine::new();

    let index_list = vec![0x00];
    machine.font.display_characters(index_list);

    println!("{}", machine.screen);
}
