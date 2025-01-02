use wg_2024::network::NodeId;
use serde::{Serialize, Deserialize};

// /-------------------.
// | RRCP Text Request |
// .-------------------/

#[derive(Serialize, Deserialize)]
pub struct TextRequest { }

// /--------------------.
// | RRCP Text Response |
// .--------------------/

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

// /----------------------.
// | RRCP Content Request |
// .----------------------/

#[derive(Serialize, Deserialize)]
pub struct ContentRequest(RemoteFile);

// /-----------------------.
// | RRCP Content Response |
// .-----------------------/

#[derive(Serialize, Deserialize)]
pub struct ContentResponse {
    content: Vec<u8>,
}
