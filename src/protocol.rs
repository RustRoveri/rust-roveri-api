use serde::{Serialize, Deserialize};
use crate::{types::ServerType, MediaAddress, UserId};

#[derive(Serialize, Deserialize)]
pub enum Request {
    // /-------------.
    // | All servers |
    // .-------------/
    Type,

    // /--------------.
    // | Text servers |
    // .--------------/
    // (NodeId is found in the routing header)
    MediaList,

    // /---------------.
    // | Media servers |
    // .---------------/
    Media(MediaAddress),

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
    // /-------------.
    // | All servers |
    // .-------------/
    Type(ServerType),

    // /--------------.
    // | Text servers |
    // .--------------/
    MediaList(Vec<MediaAddress>),

    // /---------------.
    // | Media servers |
    // .---------------/
    Media(MediaAddress, Vec<u8>),

    // /--------------.
    // | Chat servers |
    // .--------------/
    Register(RegisterStatus),
    ClientList(Vec<UserId>),
    Message(UserId, String),
}
