pub const SCREEN_WIDTH: usize = 64;
pub const SCREEN_HEIGHT: usize = 32;

#[derive(Debug)]
pub struct Display {
    pub pixels: [[u8; SCREEN_WIDTH]; SCREEN_HEIGHT],
}

impl Display {
    pub fn new() -> Self {
        Self {
            pixels: [[0_u8; SCREEN_WIDTH]; SCREEN_HEIGHT],
        }
    }

    pub fn clear(&mut self) {
        self.pixels = [[0_u8; SCREEN_WIDTH]; SCREEN_HEIGHT];
    }

    fn wrap_positions(&self, x: isize, y: isize) -> (usize, usize) {
        let position_x = x.rem_euclid(SCREEN_WIDTH as isize);
        let position_y = y.rem_euclid(SCREEN_HEIGHT as isize);

        (position_x as usize, position_y as usize)
    }

    pub fn is_pixel_set(&self, x: usize, y: usize) -> bool {
        let (x, y) = self.wrap_positions(x as isize, y as isize);

        self.pixels[y][x] == 1
    }

    pub fn set_pixel(&mut self, x: isize, y: isize, on: bool) {
        let (x, y) = self.wrap_positions(x, y);

        let is_on = self.is_pixel_set(x, y);

        if on {
            self.pixels[y][x] = if is_on { 0x00 } else { 0x01 }
        }
    }

    pub fn draw_sprite(&mut self, x: usize, y: usize, sprite: &[u8]) -> bool {
        let start_x = x % SCREEN_WIDTH;
        let start_y = y % SCREEN_HEIGHT;
        let mut collision: bool = false;

        for (row, byte) in sprite.iter().enumerate() {
            for col in 0..8 {
                if byte & (0x80 >> col) == 0 {
                    continue; // 0 bits never change the screen
                }

                let position_x = (start_x + col) % SCREEN_WIDTH;
                let position_y = (start_y + row) % SCREEN_HEIGHT;

                collision |= self.is_pixel_set(position_x, position_y);
                self.set_pixel(position_x as isize, position_y as isize, true);
            }
        }

        collision
    }
}
