mod models;
mod services;

use btleplug::api::{ CentralEvent };
use futures::{StreamExt};
use std::{
    error::Error,
    io::{self, BufRead},
    sync::{ RwLock},
};
use tokio::{sync::broadcast,};

use crate::{
    models::{data_transition::DataTransition, host::Host},
    services::{
        adapter_configurator::{get_adapter, get_adapter_events},
        data_receiver::receive_data,
        hosts_checker::check_hosts,
        send_data_service::DataSender,
    },
};

static PROCESSING_MESSAGES: RwLock<Vec<DataTransition>> = RwLock::new(Vec::new());
static AWAILABLE_HOSTS: RwLock<Vec<Host>> = RwLock::new(Vec::new());

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let adapter = get_adapter().await;
    let mut events = get_adapter_events(adapter.clone()).await;
    

    let (tx, _) = broadcast::channel::<CentralEvent>(64);

    let tx_clone = tx.clone();

    // Задача 1: читает поток и рассылает события
    let handle_reader = tokio::spawn(async move {
        loop {
            match events.next().await {
                Some(event) => {
                    // Игнорируем ошибку, если нет подписчиков
                    let _ = tx_clone.send(event);
                }
                None => break,
            }
            
            }
    });

    // Задача 2: получает события из канала
    let mut rx = tx.subscribe();
    let adapter_clone1 = adapter.clone();
    let handle_receive = tokio::spawn(async move {
        loop {
          //  println!("222222");
            match rx.recv().await {
                Ok(event) => receive_data(event, adapter_clone1.clone()).await,
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    eprintln!("Пропущено {n} событий");
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    // Задача 3: тоже получает события из канала
    let mut rx2 = tx.subscribe();
    let adapter_clone2 = adapter.clone();
    let handle_check_hosts = tokio::spawn(async move {
        loop {
            match rx2.recv().await {
                Ok(event) => check_hosts(event, adapter_clone2.clone()).await,
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    eprintln!("Пропущено {n} событий");
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    let cli_handler = tokio::spawn(async move {
        let stdin = io::stdin();

        loop {
            let mut tmp_str: String = String::new();
            match stdin.lock().read_line(&mut tmp_str) {
                Ok(x) => println!("Ok {}", x),
                Err(_) => println!("Err"),
            }
            println!("{}", tmp_str.clone());
            match DataSender::send_data(tmp_str.clone()).await {
                Ok(_) => println!("Success"),
                Err(_) => println!("Что-то не так"),
            };
            // match input {
            //     Ok(x) => DataSender::send_data(tmp_str.clone()).await?,
            //     Err(x) => (),
            // }
        }
    });

    let _ = tokio::join!(handle_reader, handle_receive, handle_check_hosts, cli_handler);
    //   DataSender::send_data("qqweqwewq".to_string()).await?;
    // receive_data().await?;
    //  DataSender::send_data("zzzzzzzz".to_string()).await?;

    println!("FINISH");
    //  tokio::signal::ctrl_c().await?;
    Ok(())
}
