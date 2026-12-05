use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_macros::ProtoCodec;

#[derive(ProtoCodec, Clone, Debug)]
pub struct FullContainerName<V: ProtoVersion> {
    pub container: V::ContainerEnumName,
    #[endianness(le)]
    pub dynamic_id: Option<i32>,
}
