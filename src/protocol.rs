use serde::{Serialize, Deserialize};
use crate::{types::ContentType, ContentAddress, UserId};

#[derive(Serialize, Deserialize)]
pub enum Request {
    // /------------------------------.
    // | Text servers / media servers |
    // .------------------------------/
    // The list of all the text/media files that can be served
    List,
    // Returns the text/media file identified by the content address
    Content(ContentAddress),

    // /--------------.
    // | Chat servers |
    // .--------------/
    // (NodeId is found in the routing header)
    Register(UserId),

    ClientList,
    Message(UserId, String),
}

#[derive(Serialize, Deserialize)]
pub enum RegisterStatus {
    Success,
    AlreadyRegistered,
    NotChatServer,
}

#[derive(Serialize, Deserialize)]
pub enum Response {
    // /------------------------------.
    // | Text servers / media servers |
    // .------------------------------/
    // The list of all the text/media files that can be served
    List(Vec<ContentAddress>),
    Content(ContentAddress, ContentType, Vec<u8>),
    ContentNotFound(ContentAddress),

    // /--------------.
    // | Chat servers |
    // .--------------/
    Register(RegisterStatus),
    ClientList(Vec<UserId>),
    Message(UserId, String),
}
