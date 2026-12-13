//! Channels: tasks that send each other values.
//!
//! The button is the one marked BOOT, on {{BUTTON}}.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::{
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    timer::timg::TimerGroup,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// What a task can send.
#[derive(Clone, Copy)]
enum Event {
    Pressed,
    Tick(u32),
}

/// A queue with room for four events that have not been read yet.
static EVENTS: Channel<CriticalSectionRawMutex, Event, 4> = Channel::new();

#[embassy_executor::task]
async fn watch_button(mut button: Input<'static>) {
    loop {
        button.wait_for_falling_edge().await;
        EVENTS.send(Event::Pressed).await;
        // Let the contacts settle before listening again.
        Timer::after(Duration::from_millis(50)).await;
    }
}

#[embassy_executor::task]
async fn tick() {
    let mut count = 0;
    loop {
        Timer::after(Duration::from_secs(2)).await;
        count += 1;
        EVENTS.send(Event::Tick(count)).await;
    }
}

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let button = Input::new(peripherals.{{BUTTON}}, InputConfig::default().with_pull(Pull::Up));
    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());

    spawner.spawn(watch_button(button).unwrap());
    spawner.spawn(tick().unwrap());

    loop {
        // Sleeps until an event is there, whoever sent it.
        match EVENTS.receive().await {
            Event::Pressed => {
                led.toggle();
                println!("pressed");
            }
            Event::Tick(count) => println!("tick {}", count),
        }
    }
}
