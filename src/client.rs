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
    DroneLimitReached,
    NoDroneWithId(NodeId),
    PacketSent(Packet),
}

pub trait ClientGui {
    fn ui(&mut self, ctx: &egui::Context, ui: &mut egui::Ui);
}

pub enum GuiClientMessage {
    Message { dst: NodeId, data: Vec<u8> },
    ServerTypes,
}

pub enum ClientGuiMessage {
    Message { src: NodeId, data: Vec<u8> },
    ServerTypes(Vec<(NodeId, ServerType)>),
    Error(String),
}
