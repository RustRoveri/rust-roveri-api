use crossbeam_channel::{Receiver, Sender};
use fixedbitset::FixedBitSet;
use wg_2024::{controller::DroneEvent, network::NodeId, packet::Packet};

use crate::{
    ClientEvent, ClientGuiMessage, ClientType, Command, DroneImpl, GuiClientMessage, NodeType,
    ServerEvent, ServerType, MAX_CLIENT_TYPES, MAX_IMPL, MAX_NODES, MAX_SERVER_TYPES,
};

/// A request from the main GUI to the simulation controller.
///
/// Each variant describes a specific action that the GUI wants the controller
/// to perform. The controller will then respond with a corresponding
/// [`GUIResponse`] indicating success or failure.
#[derive(Clone, Debug, PartialEq)]
pub enum GUIRequest {
    /// Requests creation of a new drone node.
    ///
    /// - `NodeId` is the unique ID for this drone.
    /// - `Option<DroneImpl>` is an optional drone implementation variant.
    /// - `f32` is the drone’s packet drop rate (0.0 to 1.0).
    /// - `Vec<NodeId>` is the list of node IDs to which the drone will connect as neighbors.
    AddDrone(NodeId, Option<DroneImpl>, f32, Vec<NodeId>),

    /// Requests creation of a new client node.
    ///
    /// - `NodeId` is the unique ID for this client.
    /// - `Vec<NodeId>` is the list of neighbor IDs for this client.
    /// - `Option<ClientType>` is an optional client type (e.g., Browser or Chat).
    AddClient(NodeId, Vec<NodeId>, Option<ClientType>),

    /// Requests creation of a new server node.
    ///
    /// - `NodeId` is the unique ID for this server.
    /// - `Vec<NodeId>` is the list of neighbor IDs for this server.
    /// - `Option<ServerType>` is an optional server type (e.g., ContentMedia, ContentText, or Chat).
    AddServer(NodeId, Vec<NodeId>, Option<ServerType>),

    /// Requests removal of the node (drone, client, or server) with the given ID.
    ///
    /// The simulation controller may refuse if removing this node breaks the network’s constraints.
    RemoveNode(NodeId),

    /// Requests addition of a link (edge) between two existing nodes.
    AddLink(NodeId, NodeId),

    /// Requests removal of a link (edge) between two existing nodes.
    RemoveLink(NodeId, NodeId),

    /// Requests updating the packet drop rate (PDR) of a drone node.
    ///
    /// - `NodeId` is the drone’s ID.
    /// - `f32` is the new PDR value to set.
    SetPDR(NodeId, f32),

    /// Requests updating the media path of a server node.
    ///
    /// - `NodeId` is the server’s ID.
    /// - `String` is the new media path to set.
    SetMediaPath(NodeId, String),

    // Reset,

    // Requests to disable the sc to print the debug-infos of the activity of nodes.
    DisableDebugInfo, 

    // Requests to enable the sc to print the debug-infos of the activity of nodes.
    EnableDebugInfo
}

/// A response from the simulation controller back to the main GUI.
///
/// Each variant corresponds to the result of a particular request.
/// On success, a tuple is returned with relevant data. On failure,
/// a string error message is included.
#[derive(Clone, Debug)]
pub enum GUIResponse {
    /// Result of creating a drone node.
    ///
    /// - `Ok((NodeId, DroneImpl, f32, Vec<NodeId>))` indicates the drone was created
    /// with the given node ID, implementation, PDR and neighbors, respectively.
    /// - `Err(String)` indicates the drone would break some network topology constraints.
    AddDrone(Result<(NodeId, DroneImpl, f32, Vec<NodeId>), String>),

    /// Result of creating a client node.
    ///
    /// - `Ok((NodeId, Vec<NodeId>, ClientType, Sender<GuiClientMessage>, Receiver<ClientGuiMessage>))`
    /// indicates the client was created, with the given ID, neighbors, type, and channels to comunicate with   
    /// its GUI, respectively.
    /// - `Err(String)` indicates the client would break some network topology constraints.
    AddClient(
        Result<
            (
                NodeId,
                Vec<NodeId>,
                ClientType,
                Sender<GuiClientMessage>,
                Receiver<ClientGuiMessage>,
            ),
            String,
        >,
    ),

    /// Result of creating a server node.
    ///
    /// - `Ok((NodeId, Vec<NodeId>, ServerType))` indicates the server was created, with the given ID,  
    /// neighbors, and type, respectively.
    /// - `Err(String)` indicates the server would break some network topology constraints.
    AddServer(Result<(NodeId, Vec<NodeId>, ServerType), String>),

    /// Result of removing a node.
    ///
    /// - `Ok(NodeId)` indicates the node was successfully removed.
    /// - `Err(String)` indicates removing the node would break some network topology constraints.
    RemoveNode(Result<NodeId, String>),

    /// Result of adding a link (edge) between nodes.
    ///
    /// - `Ok((NodeId, NodeId))` indicates success.
    /// - `Err(String)` indicates the link would break some network topology constraints.
    AddLink(Result<(NodeId, NodeId), String>),

    /// Result of removing a link (edge) between nodes.
    ///
    /// - `Ok((NodeId, NodeId))` indicates success.
    /// - `Err(String)` indicates removing the link would break some network topology constraints.
    RemoveLink(Result<(NodeId, NodeId), String>),

    /// Result of setting a drone node’s packet drop rate.
    ///
    /// - `Ok((NodeId, f32))` indicates the node’s PDR is successfully updated.
    /// - `Err(String)` indicates the PDR is invalid.
    SetPDR(Result<(NodeId, f32), String>),

    /// Result of setting a server node’s media path.
    ///
    /// - `Ok(NodeId)` indicates success.
    /// - `Err(String)` indicates `NodeId` is not the id of a server.
    SetMediaPath(Result<NodeId, String>),
}

/// Stores the receiving and sending channels for `DroneEvent` messages.   
///
/// It's aim is to reduce the no. of parameters passed to the SC by the network initializer.
#[derive(Clone, Debug)]
pub struct DroneChannels {
    /// Channel receiver for `DroneEvent` messages coming in from the drone logic.
    pub rx: Receiver<DroneEvent>,
    /// Channel sender for `DroneEvent` messages going out to the drone logic.
    pub sx: Sender<DroneEvent>,
}

impl DroneChannels {
    /// Default, and only, constructor.
    pub fn new(rx: Receiver<DroneEvent>, sx: Sender<DroneEvent>) -> Self {
        Self { rx, sx }
    }
}

/// Stores the receiving and sending channels for `ClientEvent` messages.   
///
/// It's aim is to reduce the no. of parameters passed to the SC by the network initializer.
#[derive(Clone, Debug)]
pub struct ClientChannels {
    /// Channel receiver for `ClientEvent` messages from the client logic.
    pub rx: Receiver<ClientEvent>,
    /// Channel sender for `ClientEvent` messages going to the client logic.
    pub sx: Sender<ClientEvent>,
}

impl ClientChannels {
    /// Default, and only, constructor.
    pub fn new(rx: Receiver<ClientEvent>, sx: Sender<ClientEvent>) -> Self {
        Self { rx, sx }
    }
}

/// Stores the receiving and sending channels for `ServerEvent` messages.   
///
/// It's aim is to reduce the no. of parameters passed to the SC by the network initializer.
#[derive(Clone, Debug)]
pub struct ServerChannels {
    /// Channel receiver for `ServerEvent` messages from the server logic.
    pub rx: Receiver<ServerEvent>,
    /// Channel sender for `ServerEvent` messages going to the server logic.
    pub sx: Sender<ServerEvent>,
}

impl ServerChannels {
    /// Default, and only, constructor.
    pub fn new(rx: Receiver<ServerEvent>, sx: Sender<ServerEvent>) -> Self {
        Self { rx, sx }
    }
}

/// Stores the channels that connect the main GUI with the simulation controller.   
///
/// It's aim is to reduce the no. of parameters passed to the SC by the network initializer.
#[derive(Clone, Debug)]
pub struct SCChannels {
    /// Channel receiver for [`GUIRequest`] messages sent by the GUI.
    pub rx_request: Receiver<GUIRequest>,
    /// Channel sender for [`GUIResponse`] messages back to the GUI.
    pub sx_response: Sender<GUIResponse>,
}

impl SCChannels {
    /// Default, and only, constructor.
    pub fn new(rx_request: Receiver<GUIRequest>, sx_response: Sender<GUIResponse>) -> Self {
        Self {
            rx_request,
            sx_response,
        }
    }
}

/// Stores the channels that connect the main GUI with the simulation controller.   
///
/// It's aim is to reduce the no. of parameters passed to the GUI by the network initializer.
#[derive(Clone, Debug)]
pub struct GUIChannels {
    /// Channel receiver for [`GUIResponse`] messages sent by the SC.
    pub rx_response: Receiver<GUIResponse>, 
    /// Channel sender for [`GUIRequest`] messages to the SC.
    pub sx_request: Sender<GUIRequest>
}

impl GUIChannels {
    /// Default, and only, constructor.
    pub fn new(rx_response: Receiver<GUIResponse>, sx_request: Sender<GUIRequest>) -> Self {
        Self {
            rx_response, 
            sx_request
        }
    }
}

/// Stores initial data structures for the simulation, including the topology,
/// command senders, and the packet send map.   
///
/// It's aim is to reduce the no. of parameters passed to the SC by the network initializer.
#[derive(Clone, Debug)]
pub struct InitData {
    /// Array where each entry corresponds to a node ID and contains `(NodeType, FixedBitSet)`
    /// representing the node's type and adjacency set.
    pub topology: [(NodeType, FixedBitSet); MAX_NODES],
    /// Array representing the command channels for each node.
    pub senders: [Command; MAX_NODES],
    /// Array for storing the packet sending channels for each node.
    pub packet_send_map: [Option<Sender<Packet>>; MAX_NODES],
}

impl InitData {
    /// Default, and only, constructor.
    pub fn new(
        topology: [(NodeType, FixedBitSet); MAX_NODES],
        senders: [Command; MAX_NODES],
        packet_send_map: [Option<Sender<Packet>>; MAX_NODES],
    ) -> Self {
        Self {
            topology,
            senders,
            packet_send_map,
        }
    }
}

/// Stores initial distribution of each node type, updated corresponding to the configuration file.
///
/// It's aim is to reduce the no. of parameters passed to the SC by the network initializer.
#[derive(Clone, Debug)]
pub struct Distros {
    pub drones: [usize; MAX_IMPL],
    pub clients: [usize; MAX_CLIENT_TYPES],
    pub servers: [usize; MAX_SERVER_TYPES],
}

impl Distros {
    /// Default, and only, constructor.
    pub fn new(
        drones: [usize; MAX_IMPL],
        clients: [usize; MAX_CLIENT_TYPES],
        servers: [usize; MAX_SERVER_TYPES],
    ) -> Self {
        Self {
            drones,
            clients,
            servers,
        }
    }
}
