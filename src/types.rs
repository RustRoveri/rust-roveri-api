use serde::{Serialize, Deserialize};

pub type FloodId = u64;
pub type SourceId = u64;
pub type SessionId = u64;
pub type FragmentIndex = u64;
pub type FragmentId = (SessionId, FragmentIndex);

#[derive(Serialize, Deserialize)]
pub enum ServerType {
    ContentText,
    ContentMedia,
    Chat,
}

type MediaAddress = String;
type UserId = String;
