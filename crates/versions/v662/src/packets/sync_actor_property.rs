use std::collections::HashMap;
use nexus_protocol_macros::{packet, ProtoCodec};

#[packet(id = 165, direction = "server_to_client")]
#[derive(ProtoCodec, Clone, Debug)]
pub struct SyncActorPropertyPacket {
    #[nbt]
    pub property_data: HashMap<String, nexus_nbt::Value>,
}
