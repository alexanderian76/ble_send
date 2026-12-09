use btleplug::api::{Central, CentralEvent,Peripheral as _};
use btleplug::platform::{Adapter};

use std::sync::Arc;

use crate::models::data_transition::{DataTransition};
use crate::PROCESSING_MESSAGES;

fn bytes_to_string(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

pub async fn receive_data(event: CentralEvent, adapter: Arc<Adapter>) {
    // Событие может быть "DeviceDiscovered" или "DeviceUpdated"
    // В обоих случаях пробуем прочитать свойства периферии
    if let Ok(peripherals) = adapter.peripherals().await {
        for p in peripherals {
            if let Ok(Some(props)) = p.properties().await {
                // Выводим всё, что видно без подключения
                //"70:D8:23:B7:C2:43"
                if p.address().to_string() != "10:E1:8E:51:27:E7"
                    || p.address().to_string() == "70:D8:23:B7:C2:43"
                {
                    for (company_id, data) in &props.manufacturer_data {
                        if data.len() < 30 {
                            continue;
                        }
                        println!(
                            "  Manufacturer 0x{:04X}: \"{}\"",
                            company_id,
                            bytes_to_string(data)
                        );
                        let message_type = company_id.clone();
                        PROCESSING_MESSAGES.write().unwrap().push(
                            DataTransition::from_manufacturer_data(
                                company_id.clone(),
                                data.clone(),
                            ),
                        );
                    }
                    println!(
                        "Адрес: {:?} | Имя: {:?} | RSSI: {:?} | Данные: {:?}",
                        p.address(),
                        props.local_name,
                        props.rssi,
                        props.manufacturer_data
                    );
                }
            }
        }
    }

    //  Ok(())
}
