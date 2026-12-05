use nexus_protocol_macros::ProtoCodec;

#[derive(ProtoCodec, Clone, Debug)]
pub struct WebSocketPacketData {
    pub web_socket_server_uri: String,
}
