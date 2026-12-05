use nexus_protocol_macros::ProtoCodec;

#[derive(ProtoCodec, Clone, Debug)]
pub struct EduSharedUriResource {
    pub button_name: String,
    pub link_uri: String,
}
