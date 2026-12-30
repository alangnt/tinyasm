use tinyasm::{Cpu, SCREEN_HEIGHT, SCREEN_WIDTH, START_ADDRESS};

#[test]
fn starts_at_the_program_address() {
    let cpu = Cpu::new();

    assert_eq!(cpu.program_counter(), START_ADDRESS);
    assert_eq!(cpu.index_register(), 0x0000);

    for value in cpu.registers() {
        assert_eq!(value, 0x00);
    }
}

#[test]
fn cls_instruction_clears_screen() {
    let mut cpu = Cpu::new();

    for col in 0..SCREEN_WIDTH {
        for row in 0..SCREEN_HEIGHT {
            cpu.display.set_pixel(col as isize, row as isize, true);
        }
    }

    let result = cpu.memory.write_byte(usize::from(START_ADDRESS), 0x00);
    assert_eq!(result, Ok(()));

    let result = cpu.memory.write_byte(usize::from(START_ADDRESS) + 1, 0xE0);
    assert_eq!(result, Ok(()));

    let result = cpu.execute();
    assert_eq!(result, Ok(()));

    for col in 0..SCREEN_WIDTH {
        for row in 0..SCREEN_HEIGHT {
            assert!(!cpu.display.is_pixel_set(col, row));
        }
    }
}

#[test]
fn jpi_instruction_sets_program_counter_to_nnn() {
    let mut cpu = Cpu::new();

    let result = cpu.memory.write_byte(0x200, 0x12);
    assert_eq!(result, Ok(()));

    let result = cpu.memory.write_byte(0x201, 0x34);
    assert_eq!(result, Ok(()));

    let result = cpu.execute();
    assert_eq!(result, Ok(()));

    assert_eq!(cpu.program_counter(), 0x0234);
}

#[test]
fn ld_puts_value_kk_in_register_x() {}

#[test]
fn add_vx_byte_adds_immediate_to_register() {}

#[test]
fn ld_i_sets_value_of_register_i_to_nnn() {}
