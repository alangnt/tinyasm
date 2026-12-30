use tinyasm::Cpu;

#[test]
fn draw_sprite_without_collision() {
    let mut cpu = Cpu::new();

    let _ = cpu.memory.write_byte(0x300, 0b11110101);

    // Set I = 0x300
    let _ = cpu.memory.write_byte(0x200, 0xA3);
    let _ = cpu.memory.write_byte(0x201, 0x00);

    let _ = cpu.execute();

    assert_eq!(cpu.registers()[0], 0);
    assert_eq!(cpu.registers()[1], 0);

    let _ = cpu.memory.write_byte(0x202, 0xD0);
    let _ = cpu.memory.write_byte(0x203, 0x11);

    let _ = cpu.execute();

    assert!(cpu.display.is_pixel_set(0, 0));
    assert!(cpu.display.is_pixel_set(1, 0));
    assert!(cpu.display.is_pixel_set(2, 0));
    assert!(cpu.display.is_pixel_set(3, 0));
    assert!(!cpu.display.is_pixel_set(4, 0));
    assert!(cpu.display.is_pixel_set(5, 0));
    assert!(!cpu.display.is_pixel_set(6, 0));
    assert!(cpu.display.is_pixel_set(7, 0));
}

#[test]
fn draw_sprite_with_collision() {
    let mut cpu = Cpu::new();

    let _ = cpu.memory.write_byte(0x300, 0b11110101);

    // Set I = 0x300
    let _ = cpu.memory.write_byte(0x200, 0xA3);
    let _ = cpu.memory.write_byte(0x201, 0x00);

    let _ = cpu.execute();

    assert_eq!(cpu.registers()[0], 0);
    assert_eq!(cpu.registers()[1], 0);

    // Draw for the first time
    let _ = cpu.memory.write_byte(0x202, 0xD0);
    let _ = cpu.memory.write_byte(0x203, 0x11);

    let _ = cpu.execute();

    // Draw for the second time
    let _ = cpu.memory.write_byte(0x204, 0xD0);
    let _ = cpu.memory.write_byte(0x205, 0x11);

    let _ = cpu.execute();

    assert_eq!(cpu.registers()[0x0F], 1);

    for index in 0..8 {
        assert!(!cpu.display.is_pixel_set(index, 0));
    }
}

#[test]
fn draw_sprite_near_edge_wraps_around() {
    let mut cpu = Cpu::new();

    let _ = cpu.memory.write_byte(0x300, 0xFF);
    let _ = cpu.memory.write_byte(0x301, 0xFF);

    // Set I = 0x300
    let _ = cpu.memory.write_byte(0x200, 0xA3);
    let _ = cpu.memory.write_byte(0x201, 0x00);

    let _ = cpu.execute();

    // set V[0] = 60, V[1] = 30
    let _ = cpu.memory.write_byte(0x202, 0x60);
    let _ = cpu.memory.write_byte(0x203, 0x3C);
    let _ = cpu.execute();

    assert_eq!(cpu.registers()[0], 0x3C);

    let _ = cpu.memory.write_byte(0x204, 0x61);
    let _ = cpu.memory.write_byte(0x205, 0x1F);

    let _ = cpu.execute();

    assert_eq!(cpu.registers()[1], 0x1F);

    // Draw
    let _ = cpu.memory.write_byte(0x206, 0xD0);
    let _ = cpu.memory.write_byte(0x207, 0x12);

    let _ = cpu.execute();

    for index in 0..8 {
        assert!(cpu.display.is_pixel_set((60 + index) % 64, 31));
        assert!(cpu.display.is_pixel_set((60 + index) % 64, 0));
    }
}
