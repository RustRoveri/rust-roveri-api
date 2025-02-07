use serde::{Deserialize, Serialize};
use wg_2024::network::NodeId;

pub type FloodId = u64;
pub type SourceId = u64;
pub type SessionId = u64;
pub type FragmentIndex = u64;
pub type FragmentId = (SessionId, FragmentIndex);

pub type ContentId = (NodeId, ContentName);
pub type ContentName = String;
pub type UserId = (NodeId, UserName);
pub type UserName = String;
pub type Password = String;

/// 254 (Network and broadcast addresses cannot be used)
pub const MAX_NODES: usize = NodeId::MAX.saturating_sub(1) as usize;
/// 10
pub const MAX_IMPL: usize = 10;
/// 3
pub const MAX_SERVER_TYPES: usize = 3;
/// 2
pub const MAX_CLIENT_TYPES: usize = 2;

#[derive(Clone, Debug, PartialOrd, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContentType {
    Text,
    Image,
    Audio,
}

/// Represents different types of server nodes in the network.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ServerType {
    ContentMedia = 0,
    ContentText = 1,
    Chat = 2
}

impl ServerType {
    /// Converts this `ServerType` into its associated numeric code.
    pub fn to_code(&self) -> usize {
        *self as usize
    }

    /// Attempts to construct a `ServerType` from the given numeric code.
    ///
    /// Returns `None` if `code` does not map to any known variant.
    pub fn from_code(code: usize) -> Option<Self> {
        match code {
            0 => Some(Self::ContentMedia),
            1 => Some(Self::ContentText),
            2 => Some(Self::Chat),
            _ => None,
        }
    }
}

/// Represents different types of client nodes in the network.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ClientType {
    Browser = 0,
    Chat = 1
}

impl ClientType {
    /// Converts this `ClientType` into its associated numeric code.
    pub fn to_code(&self) -> usize {
        *self as usize
    }

    /// Attempts to construct a `ClientType` from the given numeric code.
    ///
    /// Returns `None` if `code` does not map to any known variant.
    pub fn from_code(code: usize) -> Option<Self> {
        match code {
            0 => Some(Self::Browser),
            1 => Some(Self::Chat),
            _ => None,
        }
    }
}

/// Represents different implementations of drones in the network.
#[derive(Clone, Copy, Debug, PartialOrd, PartialEq, Eq)]
pub enum DroneImpl {
    CppEnjoyers = 0,
    BetterCallDrone = 1,
    RustBusters = 2,
    LockheedRustin = 3,
    Rustastic = 4,
    Rustafarian = 5,
    Rust = 6,
    Trust = 7,
    Rusteze = 8,
    BagelBomber = 9
}

impl DroneImpl {
    /// Returns an array with all possible drone implementations.
    pub fn all() -> [DroneImpl; 10] {
        [
            DroneImpl::CppEnjoyers,
            DroneImpl::BetterCallDrone,
            DroneImpl::RustBusters,
            DroneImpl::LockheedRustin,
            DroneImpl::Rustastic,
            DroneImpl::Rustafarian,
            DroneImpl::Rust,
            DroneImpl::Trust,
            DroneImpl::Rusteze,
            DroneImpl::BagelBomber,
        ]
    }

    /// Returns a human‐readable label (string) for this drone implementation.
    ///
    /// Useful for displaying the variant in a GUI or logs.
    pub fn label(&self) -> &'static str {
        match self {
            DroneImpl::CppEnjoyers => "CppEnjoyers",
            DroneImpl::BetterCallDrone => "BetterCallDrone",
            DroneImpl::RustBusters => "RustBusters",
            DroneImpl::LockheedRustin => "LockheedRustin",
            DroneImpl::Rustastic => "Rustastic",
            DroneImpl::Rustafarian => "Rustafarian",
            DroneImpl::Rust => "Rust",
            DroneImpl::Trust => "Trust",
            DroneImpl::Rusteze => "Rusteze",
            DroneImpl::BagelBomber => "BagelBomber",
        }
    }

    /// Converts this `DroneImpl` variant into its associated numeric code.
    pub fn to_code(&self) -> usize {
        *self as usize
    }

    /// Attempts to construct a `DroneImpl` from the given numeric code.
    ///
    /// Returns `None` if `code` does not map to any known variant.
    pub fn from_code(code: usize) -> Option<Self> {
        match code {
            0 => Some(DroneImpl::CppEnjoyers),
            1 => Some(DroneImpl::BetterCallDrone),
            2 => Some(DroneImpl::RustBusters),
            3 => Some(DroneImpl::LockheedRustin),
            4 => Some(DroneImpl::Rustastic),
            5 => Some(DroneImpl::Rustafarian),
            6 => Some(DroneImpl::Rust),
            7 => Some(DroneImpl::Trust),
            8 => Some(DroneImpl::Rusteze),
            9 => Some(DroneImpl::BagelBomber),
            _ => None,
        }
    }
}
