use crossbeam_channel::Sender;
use wg_2024::network::NodeId;
use wg_2024::packet::Packet;

pub enum ClientCommand {
    AddDrone(NodeId, Sender<Packet>),
    RemoveDrone(NodeId),
    Crash,
}

pub enum ClientEvent {
    PacketSent(Packet),
}

pub type GuiMessage = (NodeId, Vec<u8>);
