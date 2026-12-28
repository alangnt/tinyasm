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

    fn wrap_positions(&self, x: usize, y: usize) -> (usize, usize) {
        let mut position_x = x;
        let mut position_y = y;

        while position_x >= SCREEN_WIDTH {
            position_x = position_x - SCREEN_WIDTH;
        }
        while position_y >= SCREEN_HEIGHT {
            position_y = position_y - SCREEN_HEIGHT;
        }

        (position_x, position_y)
    }
    fn wrap_i_positions(&self, x: isize, y: isize) -> (usize, usize) {
        let mut position_x = x;
        let mut position_y = y;

        let screen_width: isize = SCREEN_WIDTH as isize;
        let screen_height: isize = SCREEN_HEIGHT as isize;

        if position_x < 0 {
            // Case x is negative
            while position_x < 0 {
                position_x = screen_width + position_x;
            }
        } else if position_x >= screen_width {
            // Case x is more than screen width
            while position_x >= screen_width {
                position_x = position_x - screen_width;
            }
        }

        if position_y < 0 {
            // Case y is negative
            while position_y < 0 {
                position_y = screen_height + position_y;
            }
        } else if position_y >= screen_height {
            // Case y is more than screen height
            while position_y >= screen_height {
                position_y = position_y - screen_height;
            }
        }

        (position_x as usize, position_y as usize)
    }

    pub fn is_pixel_set(&self, x: usize, y: usize) -> bool {
        let (x, y) = self.wrap_positions(x, y);

        self.pixels[y][x] == 1
    }

    pub fn set_pixel(&mut self, x: isize, y: isize, on: bool) {
        let (x, y) = self.wrap_i_positions(x, y);

        let is_on = self.is_pixel_set(x, y);

        if on {
            self.pixels[y][x] = if is_on { 0x00 } else { 0x01 }
        }
    }
}
