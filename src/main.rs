use bluer::adv::{Advertisement, AdvertisementHandle};
use bluer::{Adapter, AdapterEvent, Session};
use std::collections::BTreeMap;
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Подключение к сессии D-Bus и получение первого адаптера (обычно hci0)
    let session = Session::new().await?;
    let adapter = session.default_adapter().await?;

    // Включение питания адаптера (если ещё не включён)
    if !adapter.is_powered().await? {
        adapter.set_powered(true).await?;
    }

    // Данные для отправки (не более ~26 байт)
    let message = b"Hello_World";
    let manufacturer_id: u16 = 0xFFFF; // Тестовый ID

    // Создание объекта рекламы
    let mut manufacturer_data = BTreeMap::new();
    manufacturer_data.insert(0xFFFF, b"Hello_World".to_vec());

    let mut adv = Advertisement {
        manufacturer_data: manufacturer_data,
        discoverable: None, // соответствует вашей первоначальной логике — не делать устройство обнаружимым
        ..Default::default()
    };
    adv.manufacturer_data
        .insert(manufacturer_id, message.to_vec());
    // Отключаем встроенное имя устройства, чтобы сэкономить место
    adv.discoverable = None;

    // Регистрация рекламы; возвращаемый handle должен оставаться в области видимости,
    // иначе реклама немедленно прекратится (RAII)[citation:4]
    let _handle: AdvertisementHandle = adapter.advertise(adv).await?;

    println!("Реклама запущена. Нажмите Ctrl+C для остановки.");

    // Ожидание сигнала завершения
    tokio::signal::ctrl_c().await?;
    Ok(())
}
