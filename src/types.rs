use serde::{Deserialize, Serialize};
use wg_2024::network::NodeId;

pub type FloodId = u64;
pub type SourceId = u64;
pub type SessionId = u64;
pub type FragmentIndex = u64;
pub type FragmentId = (SessionId, FragmentIndex);

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ServerType {
    ContentText = 0,
    ContentMedia = 1,
    Chat = 2,
}

impl ServerType {
    pub fn to_index(&self) -> usize {
        *self as usize
    }
}

#[derive(Clone, Debug, PartialOrd, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContentType {
    Text,
    Image,
    Audio,
}

pub type ContentId = (NodeId, ContentName);
pub type ContentName = String;
pub type UserId = (NodeId, UserName);
pub type UserName = String;
pub type Password = String;

pub const MAX_NODES: usize = 256;
pub const MAX_IMPL: usize = 10;
pub const MAX_SERVER_TYPES: usize = 3;
