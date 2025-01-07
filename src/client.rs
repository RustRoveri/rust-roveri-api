use crossbeam_channel::Sender;
use wg_2024::network::NodeId;
use wg_2024::packet::Packet;

pub enum ClientCommand {
    AddDrone(NodeId, Sender<Packet>),
    RemoveDrone(NodeId),
    Crash,
}

pub enum ClientEvent {
    // ...
}

//pub struct GuiMessageAttempt {
//    pub dst: NodeId,
//    pub data: Vec<u8>,
//}
//
//pub enum GuiMessage {
//    GetServers,
//    Message(GuiMessageAttempt),
//}
//
//pub enum ClientMessage {
//    Servers(Vec<NodeId>),
//    Message(NodeId, Vec<u8>),
//}
