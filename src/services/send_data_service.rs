use std::collections::BTreeMap;
use std::error::Error;
use std::sync::Arc;
use std::time::Duration;

use btleplug::api::bleuuid::BleUuid;
use corebluetooth::{
    AdvertisementData, BluetoothUuid, PeripheralManager, PeripheralManagerOptions,
};
use serde_json::Value;
use crate::PROCESSING_MESSAGES;

fn bytes_to_string(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

pub struct DataSender;

impl DataSender {
    pub async fn send_data(message: String) -> Result<(), Box<dyn Error>> {
        // Подключение к сессии D-Bus и получение первого адаптера (обычно hci0)
        // let device_id = BluetoothUuid::from_string("67e55044-10b1-426f-9247-bb680e5fe0c8");
        let device_id_bytes = "67e55044-10b1-426f-9247-bb680e5fe0c8".as_bytes();

        // Данные для отправки (не более ~26 байт)

        // let message = b"Hello_World11111111112321332843tr3q74t3q74fwgfyuewygfewufhuwhfiuwef7438y287348748777777777777777777";

        // Первые 2 байта MAC станут "Company ID", остальные 4 — данными
        //  let company_id = u16::from_le_bytes([addr_bytes[0], addr_bytes[1]]);
        let company_id = 1;
        let mut payload = Vec::new();
        payload.extend_from_slice(device_id_bytes);

        payload.extend_from_slice(&message.clone().into_bytes());

        // Проверка лимита: 2 (Company ID) + 6 (MAC) + len(message) <= 26
        if payload.len() + 2 > 260 {
            eprintln!(
                "Слишком длинная полезная нагрузка: {} байт (макс. 24)",
                payload.len()
            );
            //  return Ok(());
        }

        let manager = PeripheralManager::new().unwrap();

        let mut adv_data = AdvertisementData::from_json_value(Value::String(bytes_to_string(&payload))).unwrap();


        manager.start_advertising(&adv_data);
        // Создание объекта рекламы
       
        println!("Реклама запущена. Нажмите Ctrl+C для остановки.");

        // Ожидание сигнала завершения
        //tokio::signal::ctrl_c().await?;
        Ok(())
    }
}
