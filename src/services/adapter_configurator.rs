use std::pin::{self, Pin};
use std::sync::Arc;
use std::time::Duration;
use btleplug::api::{Central, Manager as _, Peripheral};
use btleplug::platform::{Adapter, Manager};
use btleplug::{api::{CentralEvent, ScanFilter}};
use futures::{Stream, StreamExt};
use tokio::time;

pub async fn get_adapter() -> Arc<Adapter> {
    let manager = Manager::new().await;
    let adapters = manager.unwrap().adapters().await;
    
    let adapter: Adapter = adapters
        .unwrap_or_default()
        .into_iter()
        .next()
        .ok_or("Нет Bluetooth-адаптера")
        .unwrap();
    Arc::from(adapter)
}


pub async fn get_adapter_events(adapter: Arc<Adapter>) -> Pin<Box<dyn Stream<Item = CentralEvent> + Send>>{
    

    // 2. Запускаем сканирование (без фильтра — ловим всё)
    if adapter.start_scan(ScanFilter::default()).await.is_ok() {
        println!("Сканирование запущено. Слушаем эфир...");
    }

    // 3. Подписываемся на события о новых/обновлённых устройствах
    let events:Pin<Box<dyn Stream<Item = CentralEvent> + Send>> = adapter.events().await.unwrap();
    //time::sleep(Duration::from_secs(2)).await;
/*while let Some(event) = events.next().await {
        match event {
            CentralEvent::DeviceDiscovered(id) => {
                println!("Найдено устройство: {:?}", id);
            }
            CentralEvent::DeviceConnected(id) => {
                println!("Подключено: {:?}", id);
            }
            CentralEvent::DeviceDisconnected(id) => {
                println!("Отключено: {:?}", id);
            }
            CentralEvent::ManufacturerDataAdvertisement {
                id,
                manufacturer_data,
            } => {
                println!("Manufacturer data от {:?}: {:?}", id, manufacturer_data);
            }
            CentralEvent::ServiceDataAdvertisement { id, service_data } => {
                println!("Service data от {:?}: {:?}", id, service_data);
            }
            CentralEvent::ServicesAdvertisement { id, services } => {
                println!("Сервисы от {:?}: {:?}", id, services);
            }
            _ => {}
        }
    }*/
    events
}