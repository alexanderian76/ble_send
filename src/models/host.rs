use std::sync::Arc;

pub struct Host {
    pub address: Arc<str>,
    pub name: Arc<str>,
    pub rssi: i16,
}