use nexus_protocol_v662::enums::PlayerActionType;
use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_macros::ProtoCodec;

#[derive(ProtoCodec, Clone, Debug)]
pub struct PlayerBlockActionData<V: ProtoVersion> {
    pub action_type: PlayerActionType,
    pub position: V::BlockPos,
    #[endianness(var)]
    pub facing: i32,
}
