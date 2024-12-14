use crossbeam_channel::Sender;
use wg_2024::packet::{Fragment, Packet};
use wg_2024::network::NodeId;
use crate::types::SessionId;

pub enum ClientCommand {
    SendFragment(Fragment, SessionId),
    InsertDrone(NodeId, Sender<Packet>),
    RemoveDrone(NodeId, Sender<Packet>),
    CrashClient,
}
