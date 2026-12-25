use std::pin::{self, Pin};
use std::sync::Arc;
use bluer::monitor::{Monitor, MonitorHandle, Pattern, Type};
use bluer::{Adapter, AdapterEvent, Session};
use btleplug::api::{Central, Manager as _};

use btleplug::{api::{CentralEvent, ScanFilter}};
use futures::{Stream, StreamExt};



pub async fn get_adapter() -> Arc<Adapter> {
    let session = Session::new().await.unwrap();
    let adapter = session.default_adapter().await.unwrap();
    adapter.set_powered(true).await;
    // let manager = Manager::new().await;
    // let adapters = manager.unwrap().adapters().await;
    // let adapter: Adapter = adapters
    //     .unwrap_or_default()
    //     .into_iter()
    //     .next()
    //     .ok_or("Нет Bluetooth-адаптера")
    //     .unwrap();
    Arc::from(adapter)
}


pub async fn get_adapter_events(adapter: Arc<Adapter>) -> impl Stream<Item = AdapterEvent>{
   
    // 2. Запускаем сканирование (без фильтра — ловим всё)
    // if adapter.strstart_scan(ScanFilter::default()).await.is_ok() {
    //     println!("Сканирование запущено. Слушаем эфир...");
    // }

    // 3. Подписываемся на события о новых/обновлённых устройствах
    let events = adapter.discover_devices_with_changes().await.unwrap();
    events
}

pub async fn get_mgr(adapter: Arc<Adapter>) -> MonitorHandle {
    let mm = adapter.monitor().await.unwrap();
    let mut m = Monitor::default();
    m.monitor_type = Type::OrPatterns;
    m.patterns = Some(vec![
        Pattern {
            data_type: 0xFF,          // Manufacturer Specific Data
            start_position: 0x00,
            content: vec![0x01, 0x00], // company_id = 1 的小端表示 (0x0001)
        },
        Pattern {
            data_type: 0x01,          // Manufacturer Specific Data
            start_position: 0x00,
            content: vec![0x06], // company_id = 1 的小端表示 (0x0001)
        },
    ]);
    let mut monitor_handle = mm.register(m).await.unwrap();

monitor_handle
}