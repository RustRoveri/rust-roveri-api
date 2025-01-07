use serde::{Serialize, Deserialize};
use crate::{types::ContentType, ContentAddress, UserId};

// /------------------------------.
// | Text servers / media servers |
// .------------------------------/
#[derive(Serialize, Deserialize)]
pub enum ContentRequest {
    // The list of all the text/media files that can be served
    List,

    // Returns the text/media file identified by the content address
    Content(ContentAddress),
}

// /--------------.
// | Chat servers |
// .--------------/
#[derive(Serialize, Deserialize)]
pub enum ChatRequest {
    ClientList,
    Register(UserId),
    Message(UserId, String),
}

#[derive(Serialize, Deserialize)]
pub enum RegisterStatus {
    Success,
    AlreadyRegistered,
    NotChatServer,
}

// /------------------------------.
// | Text servers / media servers |
// .------------------------------/
#[derive(Serialize, Deserialize)]
pub enum ContentResponse {
    // The list of all the text/media files that can be served
    List(Vec<ContentAddress>),
    Content(ContentAddress, ContentType, Vec<u8>),
    ContentNotFound(ContentAddress),
}

// /--------------.
// | Chat servers |
// .--------------/
#[derive(Serialize, Deserialize)]
pub enum ChatResponse {
    Register(RegisterStatus),
    ClientList(Vec<UserId>),
    Message(UserId, String),
}
