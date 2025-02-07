use crossbeam_channel::Sender;
use serde::{Deserialize, Serialize};
use wg_2024::{controller::DroneCommand, network::NodeId};

use crate::{ClientCommand, ServerCommand};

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
    Chat = 2,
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
    Chat = 1,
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
    BagelBomber = 9,
}

impl DroneImpl {
    /// Returns an array with all possible drone implementations.
    pub fn all() -> [Self; 10] {
        [
            Self::CppEnjoyers,
            Self::BetterCallDrone,
            Self::RustBusters,
            Self::LockheedRustin,
            Self::Rustastic,
            Self::Rustafarian,
            Self::Rust,
            Self::Trust,
            Self::Rusteze,
            Self::BagelBomber,
        ]
    }

    /// Returns a human‐readable label (string) for this drone implementation.
    ///
    /// Useful for displaying the variant in a GUI or logs.
    pub fn label(&self) -> &'static str {
        match self {
            Self::CppEnjoyers => "CppEnjoyers",
            Self::BetterCallDrone => "BetterCallDrone",
            Self::RustBusters => "RustBusters",
            Self::LockheedRustin => "LockheedRustin",
            Self::Rustastic => "Rustastic",
            Self::Rustafarian => "Rustafarian",
            Self::Rust => "Rust",
            Self::Trust => "Trust",
            Self::Rusteze => "Rusteze",
            Self::BagelBomber => "BagelBomber",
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
            0 => Some(Self::CppEnjoyers),
            1 => Some(Self::BetterCallDrone),
            2 => Some(Self::RustBusters),
            3 => Some(Self::LockheedRustin),
            4 => Some(Self::Rustastic),
            5 => Some(Self::Rustafarian),
            6 => Some(Self::Rust),
            7 => Some(Self::Trust),
            8 => Some(Self::Rusteze),
            9 => Some(Self::BagelBomber),
            _ => None,
        }
    }
}

/// Enumerates the possible types of nodes in the network simulation.
#[derive(Clone, Debug)]
pub enum NodeType {
    /// Node is a Drone; stores its implementation.
    Drone(DroneImpl),
    /// Node is a Client; stores its type.
    Client(ClientType),
    /// Node is a Server; stores its type.
    Server(ServerType),
    /// Node is not in the network topology.
    None,
}

impl PartialEq for NodeType {
    fn eq(&self, other: &Self) -> bool {
        match self {
            Self::Drone(_) => matches!(other, Self::Drone(_)),
            Self::Client(_) => matches!(other, Self::Client(_)),
            Self::Server(_) => matches!(other, Self::Server(_)),
            Self::None => matches!(other, Self::None),
        }
    }
}

/// Represents the possible commands that the SC can execute.
/// Each variant carries a sender for the corresponding node type.
#[derive(Clone, Debug)]
pub enum Command {
    /// From SC to a drones.    
    /// `Sender<DroneCommand>` is the sender channel used by the SC.
    DroneCommand(Sender<DroneCommand>),
    /// From SC to clients.    
    /// `Sender<ClientCommand>` is the sender channel used by the SC.
    ClientCommand(Sender<ClientCommand>),
    /// From SC to servers.   
    /// `Sender<ServerCommand>` is the sender channel used by the SC.
    ServerCommand(Sender<ServerCommand>),
    None,
}

impl Default for Command {
    fn default() -> Self {
        Self::None
    }
}
