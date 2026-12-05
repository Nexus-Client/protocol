use std::collections::HashMap;
use nexus_protocol_macros::{packet, ProtoCodec};

#[packet(id = 119, direction = "server_to_client")]
#[derive(ProtoCodec, Clone, Debug)]
pub struct AvailableActorIdentifiersPacket {
    #[nbt]
    pub actor_info_list: HashMap<String, nexus_nbt::Value>,
}
