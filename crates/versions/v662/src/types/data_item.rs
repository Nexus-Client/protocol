use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_macros::ProtoCodec;

#[derive(ProtoCodec, Clone, Debug)]
pub struct DataItem<V: ProtoVersion> {
    pub data_item_id: V::ActorDataIDs,
    pub data_item_type: V::DataItemType,
}
