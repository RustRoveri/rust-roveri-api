use wg_2024::network::NodeId;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum DroneImpl {
    CppEnjoyers,
    BetterCallDrone,
    RustBusters,
    LockheedRustin,
    Rustastic,
    Rustafarian,
    Rust,
    Trust,
    Rusteze,
    BagelBomber,
}

pub enum GUIRequest {
    AddDrone(NodeId, Option<DroneImpl>, f32, Vec<NodeId>),
    AddClient(NodeId, Vec<NodeId>),
    AddServer(NodeId, Vec<NodeId>),
    RemoveNode(NodeId),
    AddLink(NodeId, NodeId),
    RemoveLink(NodeId, NodeId),
    SetPDR(NodeId, f32)
}

pub enum GUIResponse {
    AddDrone(Result<(NodeId, Option<DroneImpl>, f32, Vec<NodeId>), String>),
    AddClient(Result<(NodeId, Vec<NodeId>), String>),
    AddServer(Result<(NodeId, Vec<NodeId>), String>),
    RemoveNode(Result<NodeId, String>),
    AddLink(Result<(NodeId, NodeId), String>),
    RemoveLink(Result<(NodeId, NodeId), String>),
    SetPDR(Result<(NodeId, f32), String>)
}