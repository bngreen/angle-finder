#![no_std]
#![no_main]

mod angle;
mod bmi160;
mod fmt;
mod inv_sqrt;
mod madgwick;
mod quaternion;
mod state;
mod vec3;

use embassy_time::{Duration, Ticker};
use embedded_graphics::{
    mono_font::{ascii::FONT_10X20, MonoTextStyleBuilder},
    pixelcolor::BinaryColor,
    prelude::Point,
    text::{Baseline, Text},
    Drawable,
};
#[cfg(not(feature = "defmt"))]
use panic_halt as _;
use ssd1306::{
    mode::DisplayConfigAsync, prelude::DisplayRotation, size::DisplaySize128x32,
    I2CDisplayInterface, Ssd1306Async,
};

use crate::state::{StateType, STATE};

#[cfg(feature = "defmt")]
use {defmt_rtt as _, panic_probe as _};

use embassy_executor::Spawner;
use embassy_stm32::{
    bind_interrupts,
    exti::ExtiInput,
    gpio::Pull,
    i2c::{self, I2c, Master},
    mode::Async,
    peripherals,
    time::Hertz,
    Config,
};

bind_interrupts!(struct Irqs {
    I2C1_EV => i2c::EventInterruptHandler<peripherals::I2C1>;
    I2C1_ER => i2c::ErrorInterruptHandler<peripherals::I2C1>;
    I2C2_EV => i2c::EventInterruptHandler<peripherals::I2C2>;
    I2C2_ER => i2c::ErrorInterruptHandler<peripherals::I2C2>;
});

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let mut config = Config::default();
    {
        use embassy_stm32::rcc::*;
        config.rcc.hse = Some(Hse {
            freq: Hertz(8_000_000),
            mode: HseMode::Oscillator,
        });
        config.rcc.pll = Some(Pll {
            src: PllSource::HSE,
            prediv: PllPreDiv::DIV1,
            mul: PllMul::MUL9,
        });
        config.rcc.sys = Sysclk::PLL1_P;
        config.rcc.ahb_pre = AHBPrescaler::DIV1;
        config.rcc.apb1_pre = APBPrescaler::DIV2;
        config.rcc.apb2_pre = APBPrescaler::DIV1;
        config.enable_debug_during_sleep = true;
    }
    let p = embassy_stm32::init(config);
    let gyro_meas_error = angle::Angle::degrees(5.0);
    let mut madgwick = madgwick::MadgwickIMU::new(gyro_meas_error, 0.01);

    let mut config = i2c::Config::default();
    {
        config.frequency = Hertz::khz(400);
    }

    let i2c1 = i2c::I2c::new(p.I2C1, p.PB6, p.PB7, Irqs, p.DMA1_CH6, p.DMA1_CH7, config);
    let i2c2 = i2c::I2c::new(p.I2C2, p.PB10, p.PB11, Irqs, p.DMA1_CH4, p.DMA1_CH5, config);

    let button = ExtiInput::new(p.PB0, p.EXTI0, Pull::Up);

    let mut bmi160 = bmi160::BMI160::new(i2c2);
    bmi160.init().await;

    spawner.spawn(display_task(&STATE, i2c1)).unwrap();
    spawner.spawn(button_task(&STATE, button)).unwrap();

    let mut ticker = Ticker::every(Duration::from_millis(10));

    loop {
        let (acc, gyr) = bmi160.read().await;
        madgwick.update(gyr, acc);
        {
            STATE.lock().await.set_quaternion(madgwick.quaternion());
        }
        ticker.next().await;
    }
}

#[embassy_executor::task]
async fn display_task(state: &'static StateType, i2c: I2c<'static, Async, Master>) {
    let interface = I2CDisplayInterface::new(i2c);
    let mut display = Ssd1306Async::new(interface, DisplaySize128x32, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();
    display.init().await.unwrap();

    let text_style = MonoTextStyleBuilder::new()
        .font(&FONT_10X20)
        .text_color(BinaryColor::On)
        .build();

    let mut ticker = Ticker::every(Duration::from_millis(100));
    loop {
        ticker.next().await;
        display.clear_buffer();
        if let Some((roll, pitch)) = { (state.lock().await).tilt() } {
            let mut buffer: heapless::String<32> = heapless::String::new();
            use core::fmt::Write;
            write!(
                buffer,
                "{:>6.1} {:>6.1}",
                roll.to_degrees(),
                pitch.to_degrees()
            )
            .unwrap();
            Text::with_baseline(&buffer, Point::new(0, 16), text_style, Baseline::Middle)
                .draw(&mut display)
                .unwrap();
        }
        display.flush().await.unwrap();
    }
}

#[embassy_executor::task]
async fn button_task(state: &'static StateType, mut button: ExtiInput<'static>) {
    loop {
        button.wait_for_falling_edge().await;
        {
            (state.lock().await).set_zero();
        }
    }
}
