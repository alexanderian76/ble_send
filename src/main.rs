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
    let addr = adapter.address().await?;
    // Данные для отправки (не более ~26 байт)
    println!("{}", addr.to_string());
    let message = b"Hello_World";
    let addr_bytes = addr.0;
    let manufacturer_id: u16 = 0xFFFF; // Тестовый ID

    // Первые 2 байта MAC станут "Company ID", остальные 4 — данными
    let company_id = u16::from_le_bytes([addr_bytes[0], addr_bytes[1]]);

    let mut payload = Vec::new();
    payload.extend_from_slice(&addr_bytes[2..]);
    payload.extend_from_slice(message);

    // Проверка лимита: 2 (Company ID) + 6 (MAC) + len(message) <= 26
    if payload.len() + 2 > 26 {
        eprintln!(
            "Слишком длинная полезная нагрузка: {} байт (макс. 24)",
            payload.len()
        );
        return Ok(());
    }

    // Создание объекта рекламы
    let mut manufacturer_data = BTreeMap::new();
    //  manufacturer_data.insert(0xFFFF, b"Hello_World".to_vec());
    manufacturer_data.insert(company_id, payload);
    let mut adv = Advertisement {
        manufacturer_data: manufacturer_data,
        discoverable: None, // соответствует вашей первоначальной логике — не делать устройство обнаружимым
        ..Default::default()
    };

    // Отключаем встроенное имя устройства, чтобы сэкономить место
    adv.discoverable = None;
    // Вывод итогового объекта рекламы в консоль
    println!("Итоговый объект Advertisement: {:#?}", adv);
    for (company_id, bytes) in &adv.manufacturer_data {

        let mut comp_bytes: Vec<u8> = Vec::new();

        let byte1 = company_id.to_le_bytes();
        comp_bytes.push(byte1[0]);
        comp_bytes.push(byte1[1]);

        for b in &bytes[0..4] {
            comp_bytes.push(b.clone());
        }

        println!("BYTES:");
        for (byte) in comp_bytes {
            print!("{:02X}:", byte);
        }
        println!("\n");
        let as_string = String::from_utf8_lossy(&bytes[4..]);
        println!(
            "Company ID: 0x{:12X}, данные как строка: {:?}",
            company_id, as_string
        );
    }
    // Регистрация рекламы; возвращаемый handle должен оставаться в области видимости,
    // иначе реклама немедленно прекратится (RAII)[citation:4]
    let _handle: AdvertisementHandle = adapter.advertise(adv).await?;

    println!("Реклама запущена. Нажмите Ctrl+C для остановки.");

    // Ожидание сигнала завершения
    tokio::signal::ctrl_c().await?;
    Ok(())
}
