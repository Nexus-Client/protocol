use nexus_protocol_macros::{packet, ProtoCodec};

#[packet(id = 190, direction = "server_to_client")]
#[derive(ProtoCodec, Clone, Debug)]
pub struct EditorNetworkPacket {
    pub route_to_manager: bool,
    #[nbt]
    pub binary_payload: nexus_nbt::Value,
}
