use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_macros::{packet, ProtoCodec};

#[packet(id = 175, direction = "client_to_server")]
#[derive(ProtoCodec, Clone, Debug)]
pub struct SubChunkRequestPacket<V: ProtoVersion> {
    #[endianness(var)]
    pub dimension_type: i32,
    pub center_pos: V::SubChunkPos,
    pub sub_chunk_pos_offsets: Vec<V::SubChunkPosOffset>,
}
