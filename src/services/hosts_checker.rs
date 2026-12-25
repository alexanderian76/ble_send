// use std::pin::Pin;
// use std::sync::Arc;

// use bluer::{Adapter, AdapterEvent};
// use btleplug::api::{Central, CentralEvent, Manager as _, Peripheral as _, ScanFilter};
// use futures::stream::StreamExt;
// use futures::Stream;
// use tokio::time::{sleep, Duration};

// use crate::models::host::Host;
// use crate::AWAILABLE_HOSTS;

// pub async fn check_hosts(event: AdapterEvent, adapter: Arc<Adapter>) {
//     if let Ok(peripherals) = adapter.peripherals().await {
//         for p in peripherals {
//             if let Ok(Some(props)) = p.properties().await {
//                 if props.rssi.is_none() {
//                     if AWAILABLE_HOSTS
//                         .read()
//                         .unwrap()
//                         .iter()
//                         .any(|x| x.address.to_string() == p.address().to_string())
//                     {
//                         let index = AWAILABLE_HOSTS
//                             .read()
//                             .unwrap()
//                             .iter()
//                             .position(|x| x.address.to_string() == p.address().to_string());
//                         if index.is_none() {
//                             continue;
//                         }
//                         AWAILABLE_HOSTS.write().unwrap().remove(index.unwrap());
//                     }
//                     continue;
//                 }
//                 let name = props.local_name;
//                 let name_result = match name {
//                     Some(x) => x,
//                     None => "".to_string()
//                     //None => "Имя не указано".to_string(),
//                 };
//                 if name_result != "" {
//                 if !AWAILABLE_HOSTS
//                     .read()
//                     .unwrap()
//                     .iter()
//                     .any(|x| x.address.to_string() == p.address().to_string())
//                 {
//                     let address_string = p.address().to_string();
//                     let address = address_string.as_str();
//                     let rssi = match props.rssi {
//                         Some(x) => x,
//                         None => -1,
//                     };
//                     AWAILABLE_HOSTS.write().unwrap().push(Host {
//                         address: Arc::from(address),
//                         name: Arc::from(name_result.clone()),
//                         rssi,
//                     });
//                     println!("Добавлен новый хост.");
//                     println!(
//                         "Address: {}, name: {}, RSSI: {}",
//                         address, name_result, rssi
//                     );
//                 }

//                 for host in AWAILABLE_HOSTS.read().unwrap().iter() {
//                     // println!("Address: {}, name: {}", host.address, host.name);
//                 }
//             }
//             }
//         }
//     }
// }
