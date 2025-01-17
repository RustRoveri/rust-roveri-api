use serde::{Serialize, Deserialize};
use wg_2024::network::NodeId;

pub type FloodId = u64;
pub type SourceId = u64;
pub type SessionId = u64;
pub type FragmentIndex = u64;
pub type FragmentId = (SessionId, FragmentIndex);

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ServerType {
    ContentText,
    ContentMedia,
    Chat,
}

impl ServerType {
    pub fn to_index(&self) -> usize {
        match self {
            ServerType::ContentText => 0, 
            ServerType::ContentMedia => 1, 
            ServerType::Chat => 2
        }
    }
}

#[derive(Clone, Debug, PartialOrd, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContentType {
    Text,
    Image,
    Audio,
}

#[derive(Clone, Copy, Debug, PartialOrd, PartialEq, Eq)]
pub enum DroneImpl {
    CppEnjoyers,
    BetterCallDrone,
    RustBusters,
    LockheedRustin,
    Rustastic,
    Rustafarian,
    Rust,
    Trust,
    Rusteze,
    BagelBomber,
}

impl DroneImpl {
    /// Convert a `DroneImpl` variant to its corresponding index
    pub fn to_index(&self) -> usize {
        match self {
            DroneImpl::CppEnjoyers => 0,
            DroneImpl::BetterCallDrone => 1,
            DroneImpl::RustBusters => 2,
            DroneImpl::LockheedRustin => 3,
            DroneImpl::Rustastic => 4,
            DroneImpl::Rustafarian => 5,
            DroneImpl::Rust => 6,
            DroneImpl::Trust => 7,
            DroneImpl::Rusteze => 8,
            DroneImpl::BagelBomber => 9,
        }
    }
}

pub type ContentId = (NodeId, ContentName);
pub type ContentName = String;
pub type UserId = (NodeId, UserName);
pub type UserName = String;
pub type Password = String;
