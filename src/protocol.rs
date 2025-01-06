
use serde::{Serialize, Deserialize};
use crate::types::ServerType;

type MediaAddress = String;
type UserId = String;
type Message = String;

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

    // /-----------------------.
    // | Communication servers |
    // .-----------------------/
    // (NodeId is found in the routing header)
    Register(UserId),

    ClientList,
    Send(Message),
}

#[derive(Serialize, Deserialize)]
pub enum Response {
}
