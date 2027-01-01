# CHIP-8

- Memory: CHIP-8 has direct access to up to 4 kilobytes of RAM
- Display: 64 x 32 pixels (or 128 x 64 for SUPER-CHIP) monochrome, ie. black or white
- A program counter, often called just “PC”, which points at the current instruction in memory
- One 16-bit index register called “I” which is used to point at locations in memory
- A stack for 16-bit addresses, which is used to call subroutines/functions and return from them
- An 8-bit delay timer which is decremented at a rate of 60 Hz (60 times per second) until it reaches 0
- An 8-bit sound timer which functions like the delay timer, but which also gives off a beeping sound as long as it’s not 0
- 16 8-bit (one byte) general-purpose variable registers numbered 0 through F hexadecimal, ie. 0 through 15 in decimal, called V0 through VF
- VF is also used as a flag register; many instructions will set it to either 1 or 0 based on some rule, for example using it as a carry flag

## Program

Program starts at `0x200`, because addresses from `0x000` to `0x1FF` are reserved for the interpreter, where the font lives.
Program is `4096` bytes long, which means it ranges from `0x000` to `0xFFF`.

## Display

The display is an array `[[u8; 64]; 32]` where each pixel is either 1 or 0. Screen is a block in memory too, called `frame buffer`.
Sprites are XORed onto the screen:
- Sprite bit is 1 - pixel was off -> becomes on
- Sprite bit is 1 - pixel was on -> becomes off
- Sprite bit is 0 -> unchanged no matter what

## Instructions

- `00E0`: Clears the screen
- `1nnn`: 1A22 - 1 A22 - Set PC to NNN
- `3xnn`: 322A - 3 2 2A - Skip one instruction if VX is **equal** to NN
- `4xnn`: 422A - 4 2 2A - Skip one instruction if VX is **not equal** to NN
- `5xy0`: 5540 - 5 5 4 0 - Skip one instruction if VX is **equal** to VY
- `6xnn`: 6AFA - 6 A FA - Set VX to NN
- `7xnn`: 7AAB - 7 A AB - Add NN to VX
- `8xy0`: 8AB0 - 8 A B 0 - Set VX to VY
- `8xy1`: 8AB1 - 8 A B 1 - Set VX to VX OR VY
- `8xy2`: 8AB2 - 8 A B 2 - Set VX to VX AND VY
- `8xy3`: 8AB3 - 8 A B 3 - Set VX to VX XOR VY
- `8xy4`: 8AB4 - 8 A B 4 - Set VX to VX + VY
- `8xy5`: 8AB5 - 8 A B 5 - Set VX to VX - VY
- `8xy6`: 8AB6 - 8 A B 6 - Shift VX right from VY
- `8xy7`: 8AB7 - 8 A B 7 - Set VX to VY - VX
- `8xyE`: 8ABE - 8 A B E - Shift VX left from VY
- `9xyn`: 9540 - 9 5 4 0 - Skip one instruction if VX is **not equal** to VY
- `Annn`: A22A - A 22A - Set I to memory address NNN 
- `Dxyn`: D01F - D 0 1 F - VX holds the left edge, VY holds the top, sprite is F (15) rows tall
