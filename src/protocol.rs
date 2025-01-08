use serde::{Serialize, Deserialize};
use crate::{types::ContentType, ContentName, UserName};

// /------------------------------.
// | Text servers / media servers |
// .------------------------------/
#[derive(Clone, Serialize, Deserialize)]
pub enum ContentRequest {
    // The list of all the text/media files that can be served
    List,

    // Returns the text/media file identified by the content address
    Content(ContentName),
}

// /--------------.
// | Chat servers |
// .--------------/
#[derive(Clone, Serialize, Deserialize)]
pub enum ChatRequest {
    ClientList,
    Register(UserName),
    Message(UserName, String),
}

#[derive(Clone, Serialize, Deserialize)]
pub enum RegisterStatus {
    Success(UserName),
    AlreadyRegistered(UserName),
    NotChatServer,
}

// /------------------------------.
// | Text servers / media servers |
// .------------------------------/
#[derive(Clone, Serialize, Deserialize)]
pub enum ContentResponse {
    // The list of all the text/media files that can be served
    List(Vec<ContentName>),
    Content(ContentName, ContentType, Vec<u8>),
    ContentNotFound(ContentName),
    InternalServerError(String),
}

// /--------------.
// | Chat servers |
// .--------------/
#[derive(Clone, Serialize, Deserialize)]
pub enum ChatResponse {
    Register(RegisterStatus),
    ClientList(Vec<UserName>),
    Message(UserName, String),
    InternalServerError(String),
}
