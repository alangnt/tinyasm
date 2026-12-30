use crate::{Display, Keyboard, Memory, MemoryError, START_ADDRESS, StdRandom, Timer};

const NUM_CPU_STACK: usize = 16;
const NUM_CPU_REGISTERS: usize = 16;

#[derive(Debug)]
pub struct Cpu {
    pc: u16,
    sp: u16,
    i: u16,
    stack: [u8; NUM_CPU_STACK],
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
            stack: [0_u8; NUM_CPU_STACK],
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
        self.stack = [0_u8; NUM_CPU_STACK];
        self.v = [0_u8; NUM_CPU_REGISTERS];
    }

    pub fn program_counter(&self) -> u16 {
        self.pc
    }

    pub fn index_register(&self) -> u16 {
        self.i
    }

    pub fn registers(&self) -> [u8; NUM_CPU_STACK] {
        self.stack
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

    pub fn execute(&mut self) -> Result<(), MemoryError> {
        let opcode = self.memory.read_two_bytes(usize::from(self.pc))?;
        self.pc = self.pc + 2;

        // TODO
        match opcode & 0xF000 {
            0x0000 => self.execute_0(opcode),
            0x1000 => self.execute_1(opcode),
            _ => return Ok(()),
        }

        Ok(())
    }
}
