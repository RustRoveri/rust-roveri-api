use wg_2024::network::NodeId;

// /-------------------------------------.
// | RRMP (Rust Roveri Message Protocol) |
// .-------------------------------------/

// /---------------------.
// | RRMP Singup Request |
// .---------------------/
// 
// This request is done by the client to a chat server in order to register.
// It contains:
// - Magic number 51 (u8)
// - Size of the username (u32)
// - Username (undefined)
// The association between the NodeId and the username is done by the server.
// 
// +---------+---------------------+----------------------+
// | 51 (u8) | Username size (u32) | Username (undefined) |
// +---------+---------------------+----------------------+

pub const RRMP_SIGNUP_REQUEST_MAGIC: u8 = 51;
pub struct RRMPUser {
    pub client: NodeId,
    pub username: String,
}

// /----------------------.
// | RRMP Singup Response |
// .----------------------/
// 
// This request is sent by the chat server to the client to inform
// them about the outcome of the client registration. It contains:
// - Magic number 52 (u8)
// - Status code (u8)
//   - 0: Success
//   - 1: Username already taken
//   - 2: Server is not a chat server
//  
// +---------+-------------+
// | 52 (u8) | Status (u8) |
// +---------+-------------+

pub const RRMP_SIGNUP_RESPONSE_MAGIC: u8 = 52;
pub enum RRMPSignupResponseStatus {
    Success,
    UsernameTaken,
    NotChatServer,
}
