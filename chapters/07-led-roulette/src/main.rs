#![deny(unsafe_code)]
#![no_main]
#![no_std]

use cortex_m_rt::entry;
use embedded_hal::delay::DelayNs;
use microbit::{
    display::blocking::Display,
    hal::{timer::Instance, Timer},
    Board,
};
use panic_rtt_target as _;

const LIGHT_TIMER: u32 = 500;

struct Coordinate {
    x: usize,
    y: usize,
}

impl Coordinate {
    const MAX: usize = 5;

    fn all() -> impl Iterator<Item = Self> {
        (0..Self::MAX).flat_map(|y| (0..Self::MAX).map(move |x| Self { x, y }))
    }
}

fn display_led<T: Instance>(
    display: &mut Display,
    coordinate: Coordinate,
    duration: u32,
    timer: &mut Timer<T>,
) {
    let mut new_leds = [[0; 5]; 5];

    new_leds[coordinate.y][coordinate.x] = 1;

    display.show(timer, new_leds, duration);
    display.clear();
    timer.delay_ms(duration / 4);
}
#[entry]
fn main() -> ! {
    let board = Board::take().unwrap();

    let mut timer = Timer::new(board.TIMER0);
    let mut display = Display::new(board.display_pins);

    loop {
        for coordinate in Coordinate::all() {
            display_led(&mut display, coordinate, LIGHT_TIMER, &mut timer);
        }
    }
}
