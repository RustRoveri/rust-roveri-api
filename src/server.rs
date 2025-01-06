use crossbeam_channel::Sender;
use std::path::Path;
use wg_2024::network::NodeId;
use wg_2024::packet::Packet;

pub enum ServerCommand {
    AddDrone(NodeId, Sender<Packet>),
    RemoveDrone(NodeId),
    SetMediaPath(Path),
    Crash,
}

pub enum ServerEvent {
    // ...
}
