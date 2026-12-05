use std::collections::HashMap;
use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_macros::{packet, ProtoCodec};

#[packet(id = 56)]
#[derive(ProtoCodec, Clone, Debug)]
pub struct BlockActorDataPacket<V: ProtoVersion> {
    pub block_position: V::NetworkBlockPosition,
    #[nbt]
    pub actor_data_tags: HashMap<String, nexus_nbt::Value>,
}
