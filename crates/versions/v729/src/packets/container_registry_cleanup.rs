use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_macros::{packet, ProtoCodec};

#[packet(id = 317, direction = "server_to_client")]
#[derive(ProtoCodec, Clone, Debug)]
pub struct ContainerRegistryCleanupPacket<V: ProtoVersion> {
    containers: Vec<V::FullContainerName>,
}
