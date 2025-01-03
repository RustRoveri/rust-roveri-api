use wg_2024::network::NodeId;
use serde::{Serialize, Deserialize};
use crate::types::ServerType;

pub enum Response {
}

// /--------------.
// | Type Request |
// .--------------/

#[derive(Serialize, Deserialize)]
pub struct ServerTypeRequest { }

// /---------------.
// | Type Response |
// .---------------/

#[derive(Serialize, Deserialize)]
pub struct ServerTypeResponse(ServerType);

// /--------------.
// | Text Request |
// .--------------/

#[derive(Serialize, Deserialize)]
pub struct TextRequest { }

// /---------------.
// | Text Response |
// .---------------/

pub type RemoteFile = (NodeId, String);

#[derive(Serialize, Deserialize)]
pub enum TextResponseStatus {
    Success,
    NotTextServer,
}

#[derive(Serialize, Deserialize)]
pub struct TextResponse {
    files: Vec<RemoteFile>,
    status: TextResponseStatus,
}

// /-----------------.
// | Content Request |
// .-----------------/

#[derive(Serialize, Deserialize)]
pub struct ContentRequest(RemoteFile);

// /------------------.
// | Content Response |
// .------------------/

#[derive(Serialize, Deserialize)]
pub struct ContentResponse {
    content: Vec<u8>,
}
