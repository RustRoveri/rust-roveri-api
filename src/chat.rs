use wg_2024::network::NodeId;
use serde::{Serialize, Deserialize};

// /------------------.
// | Register Request |
// .------------------/

#[derive(Serialize, Deserialize)]
pub struct RegisterRequest {
    client: NodeId,
    username: String,
}

// /-------------------.
// | Register Response |
// .-------------------/

#[derive(Serialize, Deserialize)]
pub enum RegisterRequestStatus {
    Success,
    UsernameTaken,
    NotChatServer,
}

#[derive(Serialize, Deserialize)]
pub struct RegisterResponse {
    status: RegisterRequestStatus
}
