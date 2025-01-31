use crate::ServerType;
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

pub trait ClientGui {
    fn ui(&mut self, ctx: &egui::Context, ui: &mut egui::Ui);
}

//pub enum GuiClientRequest {
//    Message { dst: NodeId, data: Vec<u8> },
//    ServerTypes,
//}
//
//pub enum GuiClientResponse {
//    Message { src: NodeId, data: Vec<u8> },
//    ServerTypes(Vec<(NodeId, ServerType)>),
//}
