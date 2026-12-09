use std::{collections::BTreeMap, sync::Arc};

pub enum MessageType {
    WaySearch,
    DataAnswer,
    DataSend,
    Unknown,
}

impl MessageType {
    pub fn to_message_type(byte: u16) -> MessageType {
        match byte {
            0 => MessageType::WaySearch,
            1 => MessageType::DataAnswer,
            2 => MessageType::DataSend,
            _ => MessageType::Unknown,
        }
    }
}

pub struct DataTransition {
    id: Arc<str>,
    pub receiver_id: Arc<str>,
    pub sender_id: Arc<str>,
    pub prev_leaf_id: Arc<str>,
    pub data: Option<Vec<u8>>,
    pub message_type: MessageType,
}

impl DataTransition {

    pub fn get_id(&self) -> &Arc<str> {
        &self.id
    }

    pub fn to_manufacturer_data(data: DataTransition) -> BTreeMap<u16, Vec<u8>> {
        let mut result: BTreeMap<u16, Vec<u8>> = BTreeMap::new();

        let mut payload = Vec::new();

        payload.extend_from_slice(data.id.as_bytes());
        payload.extend_from_slice(data.sender_id.as_bytes());
        payload.extend_from_slice(data.receiver_id.as_bytes());
        payload.extend_from_slice(data.prev_leaf_id.as_bytes());

        let payload_data = match data.data {
            Some(x) => x,
            None => vec![],
        };

        payload.extend_from_slice(&payload_data);

        result.insert(data.message_type as u16, payload);

        result
    }

    pub fn from_manufacturer_data(key: u16, data: Vec<u8>) -> DataTransition {
        let message_type = MessageType::to_message_type(key);

     //   println!("{:?}", &data[0..]);

        if data.len() < 30 {
            return DataTransition {
            id: Arc::from(String::from_utf8_lossy(&data[0..])),
            receiver_id: Arc::from(String::from_utf8_lossy(&data[0..])),
            sender_id: Arc::from(String::from_utf8_lossy(&data[0..])),
            prev_leaf_id: Arc::from(String::from_utf8_lossy(&data[0..])),
            data: Option::from(Vec::from(&data[0..])),
            message_type,
        };
        }
        
        DataTransition {
            id: Arc::from(String::from_utf8_lossy(&data[0..6])),
            receiver_id: Arc::from(String::from_utf8_lossy(&data[6..12])),
            sender_id: Arc::from(String::from_utf8_lossy(&data[12..18])),
            prev_leaf_id: Arc::from(String::from_utf8_lossy(&data[18..24])),
            data: Option::from(Vec::from(&data[24..])),
            message_type,
        }
    }
}
