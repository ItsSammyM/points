use crate::{PlayerGameInput, PlayerID, PlayerObject, RigidbodyObject};
use ecs::prelude::Component;
use wincode::{SchemaRead, SchemaWrite};
use wincode::error::ReadResult;

#[derive(Debug)]
#[derive(SchemaWrite, SchemaRead)]
pub enum ServerClientMessage{
    ObjectData{
        netcode_id: NetcodeId,
        rigidbody: RigidbodyObject,
        player: Option<PlayerID>
    },
    PlayerGameInput(PlayerGameInput)
}
impl ServerClientMessage{
    pub fn serialize(&self) -> Vec<u8> {
        wincode::serialize(self).unwrap()
    }
    pub fn deserialize(bytes: Vec<u8>) -> ReadResult<Self> {
        wincode::deserialize(&bytes)
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
#[derive(SchemaWrite, SchemaRead)]
pub struct NetcodeId(pub usize);