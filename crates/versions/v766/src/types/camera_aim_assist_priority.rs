use nexus_protocol_macros::ProtoCodec;

#[derive(ProtoCodec, Clone, Debug)]
pub struct CameraAimAssistPriority {
    pub name: String,
    #[endianness(le)]
    pub priority: i32,
}
