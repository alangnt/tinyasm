use crate::{Display, Keyboard, Memory, MemoryError, START_ADDRESS, StdRandom, Timer};

const NUM_CPU_STACK: usize = 16;
const NUM_CPU_REGISTERS: usize = 16;

#[derive(Debug)]
pub struct Cpu {
    pc: u16,
    sp: u16,
    i: u16,
    stack: [u16; NUM_CPU_STACK],
    v: [u8; NUM_CPU_REGISTERS],

    pub memory: Memory,
    pub display: Display,
    pub keyboard: Keyboard,
    pub timer: Timer,
    pub rng: StdRandom,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            pc: START_ADDRESS,
            sp: 0x0000,
            i: 0x0000,
            stack: [0_u16; NUM_CPU_STACK],
            v: [0_u8; NUM_CPU_REGISTERS],

            memory: Memory::new(),
            display: Display::new(),
            keyboard: Keyboard::new(),
            timer: Timer::new(),
            rng: StdRandom::from_random_seed(),
        }
    }

    pub fn reset(&mut self) {
        self.pc = START_ADDRESS;
        self.sp = 0x0000;
        self.i = 0x0000;
        self.stack = [0_u16; NUM_CPU_STACK];
        self.v = [0_u8; NUM_CPU_REGISTERS];
    }

    pub fn program_counter(&self) -> u16 {
        self.pc
    }

    pub fn index_register(&self) -> u16 {
        self.i
    }

    pub fn registers(&self) -> [u8; NUM_CPU_REGISTERS] {
        self.v
    }

    fn get_opcode_index_and_byte(&self, opcode: u16) -> (u16, u8) {
        let index = (opcode >> 8) & 0xF;
        let byte = (opcode & 0xFF) as u8;

        (index, byte)
    }

    fn get_opcode_address(&self, opcode: u16) -> u16 {
        opcode & 0x0FFF
    }

    fn get_opcode_xyn(&self, opcode: u16) -> (usize, usize, u16) {
        let x = usize::from((opcode >> 8) & 0xF);
        let y = usize::from((opcode >> 4) & 0xF);
        let n = opcode & 0xF;

        (x, y, n)
    }

    fn execute_0(&mut self, opcode: u16) {
        match opcode {
            0x00E0 => self.display.clear(),
            _ => eprintln!("[Warning] 0nnn - SYS addr is ignored."),
        }
    }

    fn execute_1(&mut self, opcode: u16) {
        self.pc = opcode & 0x0FFF;
    }

    fn execute_3(&mut self, opcode: u16) {
        let (index, byte) = self.get_opcode_index_and_byte(opcode);
        if self.v[usize::from(index)] == byte {
            self.pc += 2;
        }
    }

    fn execute_4(&mut self, opcode: u16) {
        let (index, byte) = self.get_opcode_index_and_byte(opcode);
        if self.v[usize::from(index)] != byte {
            self.pc += 2;
        }
    }

    fn execute_5(&mut self, opcode: u16) {
        let (x, y, _) = self.get_opcode_xyn(opcode);
        if self.v[x] == self.v[y] {
            self.pc += 2;
        }
    }

    fn execute_6(&mut self, opcode: u16) {
        let (index, byte) = self.get_opcode_index_and_byte(opcode);
        self.v[usize::from(index)] = byte;
    }

    fn execute_7(&mut self, opcode: u16) {
        let (index, byte) = self.get_opcode_index_and_byte(opcode);
        self.v[usize::from(index)] = self.v[usize::from(index)].wrapping_add(byte);
    }

    fn execute_8(&mut self, opcode: u16) {
        let (x, y, n) = self.get_opcode_xyn(opcode);

        match n {
            0 => self.v[x] = self.v[y],
            1 => self.v[x] = self.v[x] | self.v[y],
            2 => self.v[x] = self.v[x] & self.v[y],
            3 => self.v[x] = self.v[x] ^ self.v[y],
            4 => self.v[x] = self.v[x].wrapping_add(self.v[y]),
            5 => self.v[x] = self.v[x].wrapping_sub(self.v[y]),
            6 => {
                let value = self.v[y];
                self.v[x] = value >> 1;
                self.v[0xF] = value & 1;
            }
            7 => self.v[x] = self.v[y].wrapping_sub(self.v[x]),
            0xE => {
                let value = self.v[y];
                self.v[x] = value << 1;
                self.v[0xF] = value >> 7;
            }
            _ => println!("not a proper opcode"),
        }
    }

    fn execute_9(&mut self, opcode: u16) {
        let (x, y, _) = self.get_opcode_xyn(opcode);
        if self.v[x] != self.v[y] {
            self.pc += 2;
        }
    }

    fn execute_a(&mut self, opcode: u16) {
        let address = self.get_opcode_address(opcode);
        self.i = address;
    }

    fn execute_d(&mut self, opcode: u16) {
        let (x, y, n) = self.get_opcode_xyn(opcode);
        let sprite = self.memory.subspan(self.i, n);

        let collision =
            self.display
                .draw_sprite(usize::from(self.v[x]), usize::from(self.v[y]), sprite);
        self.v[0xF] = u8::from(collision);
    }

    pub fn execute(&mut self) -> Result<(), MemoryError> {
        let opcode = self.memory.read_two_bytes(usize::from(self.pc))?;
        self.pc = self.pc + 2;

        // TODO
        match opcode & 0xF000 {
            0x0000 => self.execute_0(opcode),
            0x1000 => self.execute_1(opcode),
            0x3000 => self.execute_3(opcode),
            0x4000 => self.execute_4(opcode),
            0x5000 => self.execute_5(opcode),
            0x6000 => self.execute_6(opcode),
            0x7000 => self.execute_7(opcode),
            0x8000 => self.execute_8(opcode),
            0x9000 => self.execute_9(opcode),
            0xA000 => self.execute_a(opcode),
            0xD000 => self.execute_d(opcode),

            _ => return Ok(()),
        }

        Ok(())
    }
}
