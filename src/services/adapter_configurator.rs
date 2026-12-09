use std::pin::{self, Pin};
use std::sync::Arc;
use btleplug::api::{Central, Manager as _};
use btleplug::platform::{Adapter, Manager};
use btleplug::{api::{CentralEvent, ScanFilter}};
use futures::Stream;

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


pub async fn get_adapter_events() -> Pin<Box<dyn Stream<Item = CentralEvent> + Send>>{
    let adapter = get_adapter().await;

    // 2. Запускаем сканирование (без фильтра — ловим всё)
    if adapter.start_scan(ScanFilter::default()).await.is_ok() {
        println!("Сканирование запущено. Слушаем эфир...");
    }

    // 3. Подписываемся на события о новых/обновлённых устройствах
    let events:Pin<Box<dyn Stream<Item = CentralEvent> + Send>> = adapter.events().await.unwrap();
    events
}