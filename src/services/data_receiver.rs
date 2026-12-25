use bluer::DeviceProperty::ManufacturerData;
use bluer::{Adapter, AdapterEvent, DeviceProperty, Session};
use btleplug::api::{Central, CentralEvent,Peripheral as _};
use futures::{FutureExt, StreamExt};

use std::sync::Arc;

use crate::models::data_transition::{DataTransition};
use crate::PROCESSING_MESSAGES;

fn bytes_to_string(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

pub async fn receive_data(event: AdapterEvent, adapter: Arc<Adapter>) {
    
    // Событие может быть "DeviceDiscovered" или "DeviceUpdated"
    // В обоих случаях пробуем прочитать свойства периферии
    if let AdapterEvent::DeviceAdded(addr) = event {
    if let device = adapter.device(addr).unwrap() {
      //  for p in events.n {
            if let props = device.all_properties().await.unwrap() {
                // Выводим всё, что видно без подключения
                for p in props {
                //"70:D8:23:B7:C2:43"
                
                if let DeviceProperty::ManufacturerData(m_data) = p {
                    
                
                
                    for (company_id, data) in &m_data {
                        if data.len() < 30 {
                          //S  continue;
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
                         println!(
                        "Адрес: {:?} | Имя: {:?} | RSSI: {:?} | Данные: {:?}",
                        device.address(),
                        device.name().await.unwrap(),
                        device.rssi().await,
                        data
                    );
                    
                    }
                    adapter.remove_device(addr).await;
                }
                    // println!(
                    //     "Адрес: {:?} | Имя: {:?} | RSSI: {:?} | Данные: {:?}",
                    //     p.address(),
                    //     props.local_name,
                    //     props.rssi,
                    //     props.manufacturer_data
                    // );
                
            }
        }
    }

    //  Ok(())
}
}