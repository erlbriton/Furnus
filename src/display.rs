// src/display.rs

use core::sync::atomic::{AtomicU8, Ordering};
use embassy_stm32::mode::Async;
use embassy_stm32::usart::UartTx;
use embassy_time::{Duration, Timer};

use crate::control;

pub const FRAME_MARKER: u8 = 0x97;
pub const FRAME_LEN: usize = 15;
pub const VREF: f32 = 1500.0;

static CURRENT_MODE: AtomicU8 = AtomicU8::new(0);
static CURRENT_TEMP: AtomicU8 = AtomicU8::new(0);

/// Вызывается там, где посчитан режим (например, в main.rs после mode_from_adc).
pub fn set_mode(mode: u8) {
    CURRENT_MODE.store(mode, Ordering::Relaxed);
}

/// Можно вызывать напрямую, если температура уже переведена в байт протокола.
pub fn set_temp(temp: u8) {
    CURRENT_TEMP.store(temp, Ordering::Relaxed);
}

fn read_temp_byte() -> u8 {
    let temp_adc = control::latest_temp_raw() as f32;
    let t_vref = control::latest_vref_raw() as f32;

    if temp_adc == 0.0 || t_vref == 0.0 {
        return CURRENT_TEMP.load(Ordering::Relaxed);
    }

    let k_vref = VREF / t_vref;
    let mut oven_temper = ((temp_adc - 592.5) / 11.83) * k_vref;

    if oven_temper.is_nan() {
        return CURRENT_TEMP.load(Ordering::Relaxed);
    }

    if oven_temper < 20.0 {
        oven_temper = 20.0; // На время наладки, как в C++
    }

    let rounded: u8 = (oven_temper + 0.5).clamp(0.0, 255.0) as u8;
    CURRENT_TEMP.store(rounded, Ordering::Relaxed);
    rounded
}

fn build_frame() -> [u8; FRAME_LEN] {
    let temp = read_temp_byte();
    let mode = CURRENT_MODE.load(Ordering::Relaxed);

    [
        FRAME_MARKER, // [0] старт
        0x10,         // [1] температура
        0x04,         // [2] режим
        temp,         // [3]
        0xC0,         // [4]
        mode,         // [5]
        0x01,         // [6]
        0x01,         // [7]
        0x00,         // [8]
        0x00,         // [9]
        0x01,         // [10]
        0x01,         // [11]
        0x01,         // [12]
        0x00,         // [13]
        FRAME_MARKER, // [14] конец
    ]
}

#[embassy_executor::task]
pub async fn display_task(mut tx: UartTx<'static, Async>) {
    loop {
        let frame = build_frame();
        let _ = tx.write(&frame).await;
        Timer::after(Duration::from_millis(200)).await;
    }
}
