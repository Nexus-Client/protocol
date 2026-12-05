use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_macros::{packet, ProtoCodec};

#[packet(id = 124, direction = "server_to_client")]
#[derive(ProtoCodec, Clone, Debug)]
pub struct LevelEventGenericPacket<V: ProtoVersion> {
    pub event_id: V::LevelEvent,
    #[nbt]
    pub event_data: nexus_nbt::Value
}
