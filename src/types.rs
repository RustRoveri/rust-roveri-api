use serde::{Serialize, Deserialize};
use wg_2024::network::NodeId;

pub type FloodId = u64;
pub type SourceId = u64;
pub type SessionId = u64;
pub type FragmentIndex = u64;
pub type FragmentId = (SessionId, FragmentIndex);

#[derive(Serialize, Deserialize)]
pub enum ServerType {
    ContentText,
    ContentMedia,
    Chat,
}

#[derive(Serialize, Deserialize)]
pub enum ContentType {
    Text,
    Image,
    Audio,
}

pub type ContentAddress = (NodeId, String);

pub fn address_to_string(address: ContentAddress) -> String {
    format!("[{}/{}]", address.0, address.1)
}

pub type UserId = String;

