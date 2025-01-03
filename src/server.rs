use crossbeam_channel::Sender;
use wg_2024::network::NodeId;
use wg_2024::packet::Packet;

pub enum ServerCommand {
    InsertDrone(NodeId, Sender<Packet>),
    RemoveDrone(NodeId),
    Crash,
}

pub enum ServerEvent {
    // ...
}