use embassy_stm32::gpio::OutputType;
use embassy_stm32::peripherals::{PA8, PA15, PB3, TIM1, TIM2, TIM3};
use embassy_stm32::time::Hertz;
use embassy_stm32::timer::low_level::{MasterMode, RoundTo, Timer};
use embassy_stm32::timer::simple_pwm::{PwmPin, SimplePwm};
use embassy_stm32::timer::qei::{Config as QeiConfig, Qei, QeiMode};
use embassy_stm32::timer::Ch1;
use embassy_stm32::Peri;

pub fn init_tim1(
    tim1: Peri<'static, TIM1>,
    ch1_pin: Peri<'static, PA8>,
) -> SimplePwm<'static, TIM1> {
    let ch1: PwmPin<'_, TIM1, Ch1> = PwmPin::new(ch1_pin, OutputType::PushPull);

    let mut pwm = SimplePwm::new(
        tim1,
        Some(ch1),
        None,
        None,
        None,
        Hertz(2563),
        Default::default(),
    );

    {
        let mut ch1 = pwm.ch1();
        ch1.enable();
        ch1.set_duty_cycle_fraction(500, 65536);
    }

    pwm
}

pub fn init_tim2(
    tim2: Peri<'static, TIM2>,
    ch1: Peri<'static, PA15>,
    ch2: Peri<'static, PB3>,
) -> Qei<'static, TIM2> {
    let config = QeiConfig {
        mode: QeiMode::Mode3,
        auto_reload: 240,
        ..Default::default()
    };

    Qei::new(tim2, ch1, ch2, config)
}

pub fn init_tim3(tim3: Peri<'static, TIM3>) -> Timer<'static, TIM3> {
    let timer = Timer::new(tim3);
    timer.set_master_mode(MasterMode::UPDATE);
    timer.set_period_clocks(420_000_000, RoundTo::Slower);
    timer.start();
    timer
}