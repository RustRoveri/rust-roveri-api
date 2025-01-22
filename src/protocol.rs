use crate::{types::ContentType, ContentName, Password, ServerType, UserName};
use serde::{Deserialize, Serialize};

// /---------.
// | Request |
// .---------/
#[derive(Serialize, Deserialize)]
pub enum Request {
    Content(ContentRequest),
    Chat(ChatRequest),
    ServerType,
}

// /----------.
// | Response |
// .----------/
#[derive(Serialize, Deserialize)]
pub enum Response {
    Content(ContentResponse),
    Chat(ChatResponse),
    ServerType(ServerType),
}

// /--------------------.
// | Text/media clients |
// .--------------------/
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ContentRequest {
    // Requests the list of all the text/media files that can be served
    List,

    // Requests the text/media file identified by the content name
    Content(ContentName),
}

// /--------------------------.
// | Text/media media servers |
// .--------------------------/
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ContentResponse {
    // The list of all the text/media files that can be served
    List(Vec<ContentName>),
    Content(ContentName, ContentType, Vec<u8>),
    ContentNotFound(ContentName),
    InternalServerError(String),
}

// /--------------.
// | Chat clients |
// .--------------/
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ChatRequest {
    ClientList(UserName),
    Register(UserName, Password),
    Login(UserName, Password),
    Logout(UserName),
    Message(UserName, UserName, String),
}

// /--------------.
// | Chat servers |
// .--------------/
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ClientListError {
    NotLogged,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum RegisterError {
    AlreadyRegistered,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum LoginError {
    NotRegistered,
    AlreadyLogged,
    WrongPassword,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum LogoutError {
    NotRegistered,
    NotLogged,
    InvalidNodeId,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum MessageError {
    RecipientNotLogged(UserName),
    RecipientNotRegistered(UserName),
    SenderNotLogged(UserName),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ChatResponse {
    // ClientList is also returned by the chat server when a
    // register or a login occurs successfully
    ClientList(UserName, Vec<UserName>),
    ClientListFailure(UserName, ClientListError),

    RegisterFailure(UserName, RegisterError),
    LoginFailure(UserName, LoginError),
    LogoutSuccess(UserName),
    LogoutFailure(UserName, LogoutError),
    Message(UserName, String),
    MessageFailure(MessageError),
    InternalServerError(String),
}
