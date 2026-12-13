//! The board this copy of the kit is for. In a sketch, Liyab writes this file for the
//! board that was chosen. This one is the board of the kit's own tests: it is no board.

pub const NAME: &str = "board of the tests";
pub const SKETCH: &str = "tests";
pub const LED: u8 = 25;
pub const HAS_LED: bool = true;
pub const LED_LIT_WHEN_LOW: bool = false;
pub const LED_IS_PIXEL: bool = false;
pub const BUTTON: u8 = 24;
pub const BUTTON_IS_A_PIN: bool = true;
pub const PINS: &[u8] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 26, 27, 28,
    29,
];
pub const SDA: u8 = 4;
pub const SCL: u8 = 5;
pub const ANALOG: u8 = 26;
pub const ANALOG_B: u8 = 27;
pub const PIN_A: u8 = 2;
pub const PIN_B: u8 = 3;
pub const PIN_C: u8 = 6;
pub const PIN_D: u8 = 7;
pub const SCK: u8 = 10;
pub const MOSI: u8 = 11;
pub const MISO: u8 = 12;
pub const CS: u8 = 13;
pub const RX: u8 = 1;
pub const TX: u8 = 0;
