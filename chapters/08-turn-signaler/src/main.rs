#![deny(unsafe_code)]
#![no_main]
#![no_std]

use cortex_m_rt::entry;
use embedded_hal::digital::InputPin;
use microbit::{display::blocking::Display, hal::Timer, Board};
use panic_rtt_target as _;

const LED_DURATION: u32 = 10;

const IDLE_LED_MATRIX: [[u8; 5]; 5] = [
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
];

const LEFT_ARROW_LED_MATRIX: [[u8; 5]; 5] = [
    [0, 0, 1, 0, 0],
    [0, 1, 0, 0, 0],
    [1, 1, 1, 1, 1],
    [0, 1, 0, 0, 0],
    [0, 0, 1, 0, 0],
];

const RIGHT_ARROW_LED_MATRIX: [[u8; 5]; 5] = [
    [0, 0, 1, 0, 0],
    [0, 0, 0, 1, 0],
    [1, 1, 1, 1, 1],
    [0, 0, 0, 1, 0],
    [0, 0, 1, 0, 0],
];

#[entry]
fn main() -> ! {
    let board = Board::take().unwrap();

    let mut timer = Timer::new(board.TIMER1);
    let mut display = Display::new(board.display_pins);

    let mut a_button = board.buttons.button_a;
    let mut b_button = board.buttons.button_b;

    loop {
        let a_is_pressed = a_button.is_low().unwrap();
        let b_is_pressed = b_button.is_low().unwrap();

        display.clear();

        match (a_is_pressed, b_is_pressed) {
            (true, false) => display.show(&mut timer, LEFT_ARROW_LED_MATRIX, LED_DURATION),
            (false, true) => display.show(&mut timer, RIGHT_ARROW_LED_MATRIX, LED_DURATION),
            (_, _) => display.show(&mut timer, IDLE_LED_MATRIX, LED_DURATION),
        }
    }
}
