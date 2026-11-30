use crate::RigidbodyObject;
use ecs::prelude::Component;
use wincode::{SchemaRead, SchemaWrite};
use wincode::error::ReadResult;

#[derive(Debug)]
#[derive(SchemaWrite, SchemaRead)]
pub enum ServerClientMessage{
    ObjectData{
        netcode_id: NetcodeId,
        rigidbody: RigidbodyObject,
    }
}
impl ServerClientMessage{
    pub fn serialize(&self) -> Vec<u8> {
        wincode::serialize(self).unwrap()
    }
    pub fn deserialize(bytes: Vec<u8>) -> ReadResult<Self> {
        wincode::deserialize(&bytes)
    }
}

#[derive(Debug, Component, PartialEq, Eq)]
#[derive(SchemaWrite, SchemaRead)]
pub struct NetcodeId(pub usize);