use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_macros::{packet, ProtoCodec};
use uuid::Uuid;

#[packet(id = 152)]
#[derive(ProtoCodec, Clone, Debug)]
pub struct EmoteListPacket<V: ProtoVersion> {
    pub runtime_id: V::ActorRuntimeID,
    pub emote_piece_ids: Vec<Uuid>,
}
