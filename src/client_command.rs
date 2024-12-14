use crate::types::SessionId;
use crossbeam_channel::Sender;
use wg_2024::network::NodeId;
use wg_2024::packet::{Fragment, Packet};

pub struct WebRequest {
    url: String,
}

pub struct WebResponse {
    content: String,
}

type MessageId = u64;
type Username = String;

pub struct Message {
    id: MessageId,
    from: String,
    to: String,
    timestamp: u64,
    content: String,
}

pub struct User {
    username: String,
    password: String,
}

pub enum ClientCommand {
    // Web browser
    SendWebRequest(WebRequest),
    RecvWebResponse(WebRequest),

    // Chat client
    UserRegister(User, NodeId),
    UserLogin(User, NodeId),
    SendMessage(Message, NodeId),

    // Control
    InsertDrone(NodeId, Sender<Packet>),
    RemoveDrone(NodeId, Sender<Packet>),
    CrashClient,
}
