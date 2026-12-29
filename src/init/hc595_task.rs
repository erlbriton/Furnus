use crate::init::spi_init::Hc595;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;

#[derive(Clone, Copy)]
pub enum Hc595Command {
    WriteByte(u8),
    WriteWord(u16),
    Reset,
    Hc595Reset,
}

// Глобальный канал — точка входа из любого файла
pub static HC595_CHANNEL: Channel<CriticalSectionRawMutex, Hc595Command, 4> = Channel::new();

// Задача владеет HC595 и обрабатывает команды
#[embassy_executor::task]
pub async fn hc595_task(mut hc595: Hc595<'static>) {
    loop {
        let cmd = HC595_CHANNEL.receive().await;

        match cmd {
            Hc595Command::WriteByte(data) => hc595.write_byte(data),
            Hc595Command::WriteWord(data) => hc595.write_word(data),
            Hc595Command::Reset => hc595.reset(),
            Hc595Command::Hc595Reset => hc595.hc595_reset(),
        }
    }
}

// --- Рабочие обёртки для вызова из любого файла ---

pub fn update_temperature(temp: u16) {
    let _ = HC595_CHANNEL.try_send(Hc595Command::WriteWord(temp));
}

pub fn reset_outputs() {
    let _ = HC595_CHANNEL.try_send(Hc595Command::Reset);
}

pub fn reset_hc595_full() {
    let _ = HC595_CHANNEL.try_send(Hc595Command::Hc595Reset);
}
