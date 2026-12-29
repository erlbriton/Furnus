// src/control/hc595_task.rs

use crate::init::spi_init::Hc595;
use embassy_sync::channel::Channel;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;

// Команды для HC595
pub enum Hc595Command {
    WriteByte(u8),
    WriteWord(u16),
    Reset,
}

// Глобальный канал — точка входа из любого файла
pub static HC595_CHANNEL: Channel<CriticalSectionRawMutex, Hc595Command, 4> = Channel::new();

// Задача владеет HC595 и обрабатывает команды
#[embassy_executor::task]
pub async fn hc595_task(mut hc595: Hc595<impl embassy_stm32::spi::Instance>) {
    loop {
        // Ждём команду из канала
        let cmd = HC595_CHANNEL.receive().await;
        
        // Используем методы Hc595 (определены один раз)
        match cmd {
            Hc595Command::WriteByte(data) => hc595.write_byte(data),
            Hc595Command::WriteWord(data) => hc595.write_word(data),
            Hc595Command::Reset => hc595.reset(),
        }
    }
}

// -----------Испoльзование из любогο фaйлa-------------------------------------

// use crate::control::hc595_task::{HC595_CHANNEL, Hc595Command};

// pub fn update_temperature(temp: u16) {
//     // Отправляем команду в HC595 из любого места
//     HC595_CHANNEL.try_send(Hc595Command::WriteWord(temp)).ok();
// }

// pub fn reset_outputs() {
//     HC595_CHANNEL.try_send(Hc595Command::Reset).ok();
// }

//---------------------Зaпуcк в main.︆rs--------------------------------------
// use init::spi_init::init_hc595;
// use control::hc595_task::hc595_task;
// use control::display::update_temperature;

// #[embassy_executor::main]
// async fn main(spawner: Spawner) {
//     let p = init::system_init::init_mcu();
    
//     // Создаём HC595
//     let hc595 = init_hc595(p.SPI3, p.PC10, p.PB5, p.PC6, p.PC9);
    
//     // Передаём ownership в задачу
//     spawner.spawn(hc595_task(hc595)).unwrap();
    
//     // Теперь можно использовать из любого места
//     update_temperature(150);
// }