#![no_std]
#![no_main]

mod control;
mod init;
use init::init_dir_3;

use control::adc_task;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_stm32::adc::SampleTime;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::spi::{BitOrder, Config, MODE_0, Spi};
use embassy_stm32::time::Hertz;
use embassy_time::{Duration, Timer};
use embedded_io_async::Write;
use init::adc_init::{init_adc1, init_adc2};
use init::timers_init::{init_tim1, init_tim2, init_tim3};
use init::uart_init::{Uart2Irqs, Uart3Irqs, init_uart1, init_uart2_ds18b20, init_uart3_tx_async};
use panic_probe as _;

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = init::system_init::init_mcu();

    let mut led = Output::new(p.PB7, Level::High, Speed::Low);

    // 1. USART1: двунаправленный, блокирующий (резерв)
    let mut uart1 = init_uart1(p.USART1, p.PA9, p.PA10);

    // 2. USART2: DS18B20, асинхронный полудуплекс
    let uart2 = init_uart2_ds18b20(p.USART2, p.PA2, p.DMA1_CH6, p.DMA1_CH5, Uart2Irqs);

    // 3. USART3: дисплей, асинхронный TX
    let mut uart3 = init_uart3_tx_async(p.USART3, p.PB10, p.DMA1_CH3, Uart3Irqs);

    uart1.blocking_write(b"uart1 ready\r\n").unwrap();
    uart3.write(b"uart3 ready\r\n").await.unwrap();

    // Проверка смены скорости на ходу для DS18B20
    uart2.set_baudrate(9600).unwrap();
    uart2.set_baudrate(115200).unwrap();

    // 4. SPI3: сдвиговый регистр HC595 (инициализация через вывод типов)
    let mut spi_config = Config::default();
    spi_config.mode = MODE_0;
    spi_config.bit_order = BitOrder::MsbFirst;
    spi_config.frequency = Hertz(21_000_000);

    let mut spi3 = Spi::new_blocking_txonly(p.SPI3, p.PC10, p.PB5, spi_config);

    let mut dir_3 = init_dir_3(p.PC4);//Создаем переменную из dir_3
    dir_3.set_high(); // Переключаем dir_3 в "1"

    // Явное указание типа u8 для литерала (каноничный способ в Rust)
    spi3.blocking_write(&[0b1010_1010u8]).unwrap();//Выдаем в UART

    defmt::info!("SPI3: данные успешно отправлены в сдвиговый регистр");

    // 5. Таймеры
    let _pwm = init_tim1(p.TIM1, p.PA8);
    let _qei = init_tim2(p.TIM2, p.PA15, p.PB3);
    let _tim3 = init_tim3(p.TIM3);

    // 6. АЦП
    let adc = init_adc1(p.ADC1);
    let (mut adc2, mut pin_pc1) = init_adc2(p.ADC2, p.PC1);

    // 7. Фоновая задача ADC1
    spawner.spawn(adc_task(adc, p.DMA2_CH0, p.PC3).unwrap());

    // 8. Основной цикл
    loop {
        Timer::after(Duration::from_secs(1)).await;

let byte: u8 = 0x55;
uart3.write(&[byte]).await.unwrap();
        
        let raw_value = adc2.blocking_read(&mut pin_pc1, SampleTime::CYCLES84);
        defmt::info!("adc2: {}", raw_value);
    }
}
