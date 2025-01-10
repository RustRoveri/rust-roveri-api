use crate::{types::ContentType, ContentName, Password, UserName};
use serde::{Deserialize, Serialize};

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
    ClientList(UserName),
    Register(UserName, Password),
    Login(UserName, Password),
    Logout(UserName),
    Message(UserName, UserName, String),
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
#[derive(Deserialize, Serialize, Clone)]
pub enum RegisterError {
    AlreadyRegistered,
}

#[derive(Deserialize, Serialize, Clone)]
pub enum LoginError {
    NotRegistered,
    AlreadyLogged,
    WrongPassword,
}

#[derive(Deserialize, Serialize, Clone)]
pub enum LogoutError {
    NotRegistered,
    NotLogged,
    InvalidNodeId,
}

#[derive(Deserialize, Serialize, Clone)]
pub enum MessageError {
    RecipientNotLogged,
    RecipientNotRegistered,
    SenderNotLogged,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum ChatResponse {
    // ClientList is also returned by the chat server when a
    // register or a login occurs successfully
    ClientList(UserName, Vec<UserName>),

    RegisterFailure(UserName, RegisterError),
    LoginFailure(UserName, LoginError),
    LogoutFailure(UserName, LogoutError),
    LogoutSuccess(UserName),
    Message(UserName, String),

    // If the error is caused by the sender then the sender
    // username is sent, otherwise we send the username of the
    // recipient
    MessageFailure(UserName, MessageError),

    InternalServerError(String),
}
