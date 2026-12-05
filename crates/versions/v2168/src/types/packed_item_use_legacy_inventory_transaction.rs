use nexus_protocol_v1001::types::ItemUseTransactionData;
use nexus_protocol_v662::types::ItemUseTransactionWithActions;

pub type PackedItemUseLegacyInventoryTransaction<V> = ItemUseTransactionWithActions<V, ItemUseTransactionData<V>, true, true>;
