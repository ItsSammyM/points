
use std::collections::HashMap;

use crate::{PlayerGameInput, PlayerID, RigidbodyObject};
use wincode::{SchemaRead, SchemaWrite};
use wincode::error::ReadResult;


#[derive(Debug)]
#[derive(SchemaWrite, SchemaRead)]
pub enum ToServerMessage{
    JoinGameRequest{num_players: u8},
    PlayerGameInput(HashMap<PlayerID, PlayerGameInput>),
}
impl ToServerMessage{
    pub fn serialize(&self) -> Vec<u8> {
        wincode::serialize(self).unwrap()
    }
    pub fn deserialize(bytes: Vec<u8>) -> ReadResult<Self> {
        wincode::deserialize(&bytes)
    }
}

#[derive(Debug)]
#[derive(SchemaWrite, SchemaRead)]
pub enum ToClientMessage{
    JoinGameResponse{player_ids: HashMap<u8, PlayerID>},
    ObjectData{
        netcode_id: NetcodeId,
        rigidbody: RigidbodyObject,
        player: Option<PlayerID>
    },
}

impl ToClientMessage{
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