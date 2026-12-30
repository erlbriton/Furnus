use core::sync::atomic::{AtomicU16, Ordering};

use embassy_stm32::adc::{Adc, AdcChannel, Exten, RingBufferedAdc, SampleTime};
use embassy_stm32::peripherals::{ADC1, ADC2, DMA2_CH0, PC1, PC3};
use embassy_stm32::triggers::TIM3_TRGO;
use embassy_stm32::Peri;
use embassy_time::{Duration, Instant};

use crate::init::adc_init::AdcIrqs;

static LATEST_TEMP_RAW: AtomicU16 = AtomicU16::new(0);
static LATEST_VREF_RAW: AtomicU16 = AtomicU16::new(0);

pub fn latest_temp_raw() -> u16 {
    LATEST_TEMP_RAW.load(Ordering::Relaxed)
}

pub fn latest_vref_raw() -> u16 {
    LATEST_VREF_RAW.load(Ordering::Relaxed)
}

const fn build_raw_adc_table() -> [u8; 4096] {
    let mut table = [0u8; 4096];
    let mut idx = 0usize;

    let segments: [(u8, usize); 11] = [
        (1, 239),
        (2, 250 + 250 + 56),
        (3, 250 + 250 + 99),
        (4, 250 + 250 + 11),
        (5, 250 + 200),
        (6, 250 + 118),
        (7, 250 + 68),
        (8, 250 + 69),
        (9, 250 + 18),
        (10, 250 + 43),
        (0, 175),
    ];

    let mut s = 0usize;
    while s < segments.len() {
        let (mode, count) = segments[s];
        let mut c = 0usize;
        while c < count {
            table[idx] = mode;
            idx += 1;
            c += 1;
        }
        s += 1;
    }

    table
}

pub static RAW_ADC: [u8; 4096] = build_raw_adc_table();

pub fn mode_from_adc(avg: u16) -> u8 {
    let idx = (avg as usize).min(RAW_ADC.len() - 1);
    RAW_ADC[idx]
}

pub struct AdcAvgFilter {
    stable: u16,
    candidate: u16,
    last_change: Instant,
    initialized: bool,
}

impl AdcAvgFilter {
    pub const fn new() -> Self {
        Self {
            stable: 0,
            candidate: 0,
            last_change: Instant::MIN,
            initialized: false,
        }
    }

    pub fn update(&mut self, avg: u16, now: Instant, deadband: u16, debounce: Duration) -> u16 {
        if !self.initialized {
            self.stable = avg;
            self.candidate = avg;
            self.last_change = now;
            self.initialized = true;
            return self.stable;
        }

        if avg.abs_diff(self.candidate) > deadband {
            self.candidate = avg;
            self.last_change = now;
        } else if avg.abs_diff(self.stable) > deadband
            && now.saturating_duration_since(self.last_change) >= debounce
        {
            self.stable = self.candidate;
        }

        self.stable
    }
}

pub fn read_adc2_avg3(adc2: &mut Adc<'static, ADC2>, pin_pc1: &mut Peri<'static, PC1>) -> u16 {
    let mut sum: u32 = 0;

    for _ in 0..3 {
        sum += u32::from(adc2.blocking_read(pin_pc1, SampleTime::CYCLES112));
    }

    (sum / 3) as u16
}

pub fn read_mode_avg(
    adc2: &mut Adc<'static, ADC2>,
    pin_pc1: &mut Peri<'static, PC1>,
    filter: &mut AdcAvgFilter,
) -> u16 {
    let raw_avg = read_adc2_avg3(adc2, pin_pc1);
    filter.update(raw_avg, Instant::now(), 15, Duration::from_millis(150))
}

#[embassy_executor::task]
pub async fn adc_task(
    mut adc: Adc<'static, ADC1>,
    dma: Peri<'static, DMA2_CH0>,
    thermistor_pin: Peri<'static, PC3>,
) {
    let mut vrefint = adc.enable_vrefint().degrade_adc();
    let mut thermistor = thermistor_pin.degrade_adc();

    let mut dma_buf = [0u16; 4];

    let mut ring: RingBufferedAdc<ADC1> = adc.into_ring_buffered(
        dma,
        &mut dma_buf,
        AdcIrqs,
        [
            (thermistor, SampleTime::CYCLES84),
            (vrefint, SampleTime::CYCLES84),
        ]
        .into_iter(),
        TIM3_TRGO,
        Exten::RISING_EDGE,
    );

    let mut measurements = [0u16; 2];

    loop {
        match ring.read(&mut measurements).await {
            Ok(_) => {
                LATEST_TEMP_RAW.store(measurements[0], Ordering::Relaxed);
                LATEST_VREF_RAW.store(measurements[1], Ordering::Relaxed);
                defmt::info!("adc: {} {}", measurements[0], measurements[1]);
            }
            Err(_) => {}
        }
    }
}
