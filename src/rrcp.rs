use wg_2024::network::NodeId;

// /-------------------------------------.
// | RRCP (Rust Roveri Content Protocol) |
// .-------------------------------------/

// /-------------------.
// | RRCP Text Request |
// .-------------------/
// 
// This request is done by the client to a text server to request the media list.
// It's simply a byte with magic number magic number 101.
// 
// +----------+
// | 101 (u8) |
// +----------+

pub const RRCP_TEXT_REQUEST_MAGIC: u8 = 101;

// /--------------------.
// | RRCP Text Response |
// .--------------------/
// 
// This response is sent by the text server to the client and contains the media
// items list in the following order:
//  - Magic number 102 (u8)
//  - Status code (u8)
//    - 0: Success
//    - 1: Server is not a text server
//  - Number of items (u32)
//  - Items
//    - Media server NodeId (u8)
//    - Size of the name of the media item (u32)
//    - Name of the media item (undefined)
// 
// +----------+-------------+----------------------+--------------------+----
// | 102 (u8) | Status (u8) | N (item count) (u32) | Item 1 server (u8) | ...
// +----------+-------------+----------------------+--------------------+----
// 
// ----+------------------------+-------------------------+----
// ... | Item 1 name size (u32) | Item 1 name (undefined) | ... 
// ----+------------------------+-------------------------+----
// 
// ----+---------------+------------------+-------------+
// ... | Item N NodeId | Item N name size | Item N name |
// ----+---------------+------------------+-------------+

pub const RRCP_TEXT_RESPONSE_MAGIC: u8 = 102;
pub enum RRCPTextResponseStatus {
    Success,
    NotTextServer,
}
pub type RRCPItemAddress = (NodeId, String);
pub type RRCPTextResponse = Vec<RRCPItemAddress>;

// /----------------------.
// | RRCP Content Request |
// .----------------------/
// 
// This request is sent by the client to the media server in order to retrieve a
// specific media item, it contains:
//  - Magic number 103 (u8)
//  - Size of the name of the media item (u32)
//  - Name of the media item (undefined)
// 
// +----------+----------------------+-----------------------+
// | 103 (u8) | Item name size (u32) | Item name (undefined) |
// +----------+----------------------+-----------------------+

pub const RRCP_CONTENT_REQUEST_MAGIC: u8 = 103;

// /-----------------------.
// | RRCP Content Response |
// .-----------------------/
// 
// This response is sent by the media server to the client and contains the
// actual media requested, it is structured this way:
//  - Magic number 104 (u8)
//  - Status code (u8)
//    - 0: Success
//    - 1: Server is not a media server
//  - Size of the content (u32)
//  - Content (undefined)
// 
// +----------+-------------+--------------------+---------------------+
// | 103 (u8) | Status (u8) | Content size (u32) | Content (undefined) |
// +----------+-------------+--------------------+---------------------+

pub const RRCP_CONTENT_RESPONSE_MAGIC: u8 = 104;
pub enum RRCPContentResponseStatus {
    Success,
    NotMediaServer,
}
pub type RRCPContentResponse = Vec<u8>;
