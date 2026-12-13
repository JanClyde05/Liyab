//! Deep sleep: nearly everything off, and a timer to wake the chip.
//!
//! No wiring. The chip prints, sleeps for ten seconds, and starts again from the top.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    main,
    rtc_cntl::{
        sleep::{LowPower, RtcSleepConfig},
        wakeup_cause,
    },
    time::{Duration, Instant},
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// How many times the chip has woken. This piece of memory is in the small part of the
/// chip that stays on through a deep sleep. It is set to zero only when power is applied.
#[esp_hal::ram(unstable(rtc_fast, persistent))]
static mut WAKES: u32 = 0;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    // The compiler cannot check a changing static. With `unsafe` we give our word that
    // nothing else touches it, which is true here: there is one task and no interrupt.
    let wakes = unsafe {
        WAKES += 1;
        WAKES
    };
    println!("Awake, time number {}. What woke me: {:?}", wakes, wakeup_cause());

    // Stands in for the work of a sensor: measure, send, done.
    delay.delay_millis(2000);

    println!("Going to sleep for ten seconds.");
    delay.delay_millis(100);

    let mut power = LowPower::new(peripherals.LPWR);
    power.set_wakeup_deadline(Instant::now() + Duration::from_secs(10));
    power.sleep_deep(RtcSleepConfig::deep())
}
