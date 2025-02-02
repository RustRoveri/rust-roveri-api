use wg_2024::network::NodeId;

use crate::{ServerType};

#[derive(Clone, Debug, PartialEq)]
pub enum GUIRequest {
    AddDrone(NodeId, Option<DroneImpl>, f32, Vec<NodeId>),
    AddClient(NodeId, Vec<NodeId>),
    AddServer(NodeId, Vec<NodeId>, Option<ServerType>),
    RemoveNode(NodeId),
    AddLink(NodeId, NodeId),
    RemoveLink(NodeId, NodeId),
    SetPDR(NodeId, f32)
}

#[derive(Clone, Debug, PartialEq)]
pub enum GUIResponse {
    AddDrone(Result<(NodeId, DroneImpl, f32, Vec<NodeId>), String>),
    AddClient(Result<(NodeId, Vec<NodeId>), String>),
    AddServer(Result<(NodeId, Vec<NodeId>, ServerType), String>),
    RemoveNode(Result<NodeId, String>),
    AddLink(Result<(NodeId, NodeId), String>),
    RemoveLink(Result<(NodeId, NodeId), String>),
    SetPDR(Result<(NodeId, f32), String>)
}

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

    pub fn code(&self) -> usize {
        *self as usize
    }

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

    pub fn from_code(code: u8) -> Option<DroneImpl> {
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
