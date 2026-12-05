use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_macros::{packet, ProtoCodec};

#[packet(id = 139)]
#[derive(ProtoCodec, Clone, Debug)]
pub struct MultiplayerSettingsPacket<V: ProtoVersion> {
    pub multiplayer_settings_packet_type: V::MultiplayerSettingsPacketType,
}
