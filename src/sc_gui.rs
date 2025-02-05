use crossbeam_channel::{Receiver, Sender};
use wg_2024::network::NodeId;

use crate::{ClientType, DroneImpl, GuiClientMessage, ClientGuiMessage, ServerType};

#[derive(Clone, Debug, PartialEq)]
pub enum GUIRequest {
    AddDrone(NodeId, Option<DroneImpl>, f32, Vec<NodeId>),
    AddClient(NodeId, Vec<NodeId>, Option<ClientType>),
    AddServer(NodeId, Vec<NodeId>, Option<ServerType>),
    RemoveNode(NodeId),
    AddLink(NodeId, NodeId),
    RemoveLink(NodeId, NodeId),
    SetPDR(NodeId, f32),
    SetMediaPath(NodeId, String)
}

#[derive(Clone, Debug)]
pub enum GUIResponse {
    AddDrone(Result<(NodeId, DroneImpl, f32, Vec<NodeId>), String>),
    AddClient(Result<(NodeId, Vec<NodeId>, ClientType, Sender<GuiClientMessage>, Receiver<ClientGuiMessage>), String>),
    AddServer(Result<(NodeId, Vec<NodeId>, ServerType), String>),
    RemoveNode(Result<NodeId, String>),
    AddLink(Result<(NodeId, NodeId), String>),
    RemoveLink(Result<(NodeId, NodeId), String>),
    SetPDR(Result<(NodeId, f32), String>),
    SetMediaPath(Result<NodeId, String>)
}
