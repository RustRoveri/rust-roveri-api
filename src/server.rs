use crossbeam_channel::Sender;
use std::io;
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
    MediaPathError(io::Error),

    // Sent by a server after receiving a command that it can't handle due to its type
    UnexpectedCommand,
    PacketSent(Packet),
}
