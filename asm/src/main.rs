use tinyasm::{Cpu, START_ADDRESS};

fn main() -> Result<(), std::io::Error> {
    let bytes = std::fs::read("programs/IBM Logo.ch8")?;

    let mut cpu = Cpu::new();

    for (index, byte) in bytes.iter().enumerate() {
        let address = usize::from(START_ADDRESS) + index;

        let _ = cpu.memory.write_byte(address, *byte);
    }

    for _ in 0..50 {
        let _ = cpu.execute();
    }

    for row in &cpu.display.pixels {
        for col in row {
            let symbol = if *col == 1 { "X" } else { " " };
            print!("{symbol}");
        }
        println!();
    }

    Ok(())
}
