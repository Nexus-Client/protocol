use nexus_protocol_macros::ProtoCodec;

#[derive(ProtoCodec, Clone, Debug)]
pub struct ScoreboardId {
    #[endianness(var)]
    pub id: i64,
}
