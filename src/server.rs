use crossbeam_channel::Sender;
use std::path::PathBuf;
use wg_2024::network::NodeId;
use wg_2024::packet::Packet;

use crate::ServerType;

pub enum ServerCommand {
    AddDrone(NodeId, Sender<Packet>),
    RemoveDrone(NodeId),
    SetMediaPath(PathBuf),
    Crash,
}

pub enum ServerEvent {
    UnexpectedCommand(ServerType),
    PacketSent(Packet),
}
