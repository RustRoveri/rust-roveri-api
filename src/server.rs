use crossbeam_channel::Sender;
use std::path::PathBuf;
use wg_2024::network::NodeId;
use wg_2024::packet::Packet;

pub enum ServerCommand {
    AddDrone(NodeId, Sender<Packet>),
    RemoveDrone(NodeId),
    SetMediaPath(PathBuf),
    Crash,
}

pub enum ServerEvent {
    //sent by a server when receives a command that cant handle due to his type
    UnexpectedCommand,
    PacketSent(Packet),
}
