#![allow(unused, clippy::too_many_lines)]
use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_traits::ProtoVersionEnums;
use nexus_protocol_traits::ProtoVersionPackets;
use nexus_protocol_traits::ProtoVersionTypes;
#[derive(Clone, std::fmt::Debug)]
pub enum V729 {
    ActorEventPacket(Box<<Self as ProtoVersionPackets>::ActorEventPacket>),
    ActorPickRequestPacket(Box<<Self as ProtoVersionPackets>::ActorPickRequestPacket>),
    AddActorPacket(Box<<Self as ProtoVersionPackets>::AddActorPacket>),
    AddBehaviourTreePacket(Box<<Self as ProtoVersionPackets>::AddBehaviourTreePacket>),
    AddItemActorPacket(Box<<Self as ProtoVersionPackets>::AddItemActorPacket>),
    AddPaintingPacket(Box<<Self as ProtoVersionPackets>::AddPaintingPacket>),
    AddPlayerPacket(Box<<Self as ProtoVersionPackets>::AddPlayerPacket>),
    AddVolumeEntityPacket(Box<<Self as ProtoVersionPackets>::AddVolumeEntityPacket>),
    AgentActionEventPacket(Box<<Self as ProtoVersionPackets>::AgentActionEventPacket>),
    AgentAnimationPacket(Box<<Self as ProtoVersionPackets>::AgentAnimationPacket>),
    AnimateEntityPacket(Box<<Self as ProtoVersionPackets>::AnimateEntityPacket>),
    AnimatePacket(Box<<Self as ProtoVersionPackets>::AnimatePacket>),
    AnvilDamagePacket(Box<<Self as ProtoVersionPackets>::AnvilDamagePacket>),
    AutomationClientConnectPacket(
        Box<<Self as ProtoVersionPackets>::AutomationClientConnectPacket>,
    ),
    AvailableActorIdentifiersPacket(
        Box<<Self as ProtoVersionPackets>::AvailableActorIdentifiersPacket>,
    ),
    AvailableCommandsPacket(Box<<Self as ProtoVersionPackets>::AvailableCommandsPacket>),
    AwardAchievementPacket(Box<<Self as ProtoVersionPackets>::AwardAchievementPacket>),
    BiomeDefinitionListPacket(Box<<Self as ProtoVersionPackets>::BiomeDefinitionListPacket>),
    BlockActorDataPacket(Box<<Self as ProtoVersionPackets>::BlockActorDataPacket>),
    BlockEventPacket(Box<<Self as ProtoVersionPackets>::BlockEventPacket>),
    BlockPickRequestPacket(Box<<Self as ProtoVersionPackets>::BlockPickRequestPacket>),
    BookEditPacket(Box<<Self as ProtoVersionPackets>::BookEditPacket>),
    BossEventPacket(Box<<Self as ProtoVersionPackets>::BossEventPacket>),
    CameraAimAssistPacket(Box<<Self as ProtoVersionPackets>::CameraAimAssistPacket>),
    CameraInstructionPacket(Box<<Self as ProtoVersionPackets>::CameraInstructionPacket>),
    CameraPacket(Box<<Self as ProtoVersionPackets>::CameraPacket>),
    CameraPresetsPacket(Box<<Self as ProtoVersionPackets>::CameraPresetsPacket>),
    CameraShakePacket(Box<<Self as ProtoVersionPackets>::CameraShakePacket>),
    ChangeDimensionPacket(Box<<Self as ProtoVersionPackets>::ChangeDimensionPacket>),
    ChangeMobPropertyPacket(Box<<Self as ProtoVersionPackets>::ChangeMobPropertyPacket>),
    ChunkRadiusUpdatedPacket(Box<<Self as ProtoVersionPackets>::ChunkRadiusUpdatedPacket>),
    ClientBoundCloseFormPacket(Box<<Self as ProtoVersionPackets>::ClientBoundCloseFormPacket>),
    ClientBoundDebugRendererPacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundDebugRendererPacket>,
    ),
    ClientBoundMapItemDataPacket(Box<<Self as ProtoVersionPackets>::ClientBoundMapItemDataPacket>),
    ClientCacheBlobStatusPacket(Box<<Self as ProtoVersionPackets>::ClientCacheBlobStatusPacket>),
    ClientCacheMissResponsePacket(
        Box<<Self as ProtoVersionPackets>::ClientCacheMissResponsePacket>,
    ),
    ClientCacheStatusPacket(Box<<Self as ProtoVersionPackets>::ClientCacheStatusPacket>),
    ClientToServerHandshakePacket(
        Box<<Self as ProtoVersionPackets>::ClientToServerHandshakePacket>,
    ),
    CodeBuilderPacket(Box<<Self as ProtoVersionPackets>::CodeBuilderPacket>),
    CodeBuilderSourcePacket(Box<<Self as ProtoVersionPackets>::CodeBuilderSourcePacket>),
    CommandBlockUpdatePacket(Box<<Self as ProtoVersionPackets>::CommandBlockUpdatePacket>),
    CommandOutputPacket(Box<<Self as ProtoVersionPackets>::CommandOutputPacket>),
    CommandRequestPacket(Box<<Self as ProtoVersionPackets>::CommandRequestPacket>),
    CompletedUsingItemPacket(Box<<Self as ProtoVersionPackets>::CompletedUsingItemPacket>),
    CompressedBiomeDefinitionListPacket(
        Box<<Self as ProtoVersionPackets>::CompressedBiomeDefinitionListPacket>,
    ),
    ContainerClosePacket(Box<<Self as ProtoVersionPackets>::ContainerClosePacket>),
    ContainerOpenPacket(Box<<Self as ProtoVersionPackets>::ContainerOpenPacket>),
    ContainerRegistryCleanupPacket(
        Box<<Self as ProtoVersionPackets>::ContainerRegistryCleanupPacket>,
    ),
    ContainerSetDataPacket(Box<<Self as ProtoVersionPackets>::ContainerSetDataPacket>),
    CorrectPlayerMovePredictionPacket(
        Box<<Self as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket>,
    ),
    CraftingDataPacket(Box<<Self as ProtoVersionPackets>::CraftingDataPacket>),
    CreatePhotoPacket(Box<<Self as ProtoVersionPackets>::CreatePhotoPacket>),
    CreativeContentPacket(Box<<Self as ProtoVersionPackets>::CreativeContentPacket>),
    CurrentStructureFeaturePacket(
        Box<<Self as ProtoVersionPackets>::CurrentStructureFeaturePacket>,
    ),
    DeathInfoPacket(Box<<Self as ProtoVersionPackets>::DeathInfoPacket>),
    DebugInfoPacket(Box<<Self as ProtoVersionPackets>::DebugInfoPacket>),
    DimensionDataPacket(Box<<Self as ProtoVersionPackets>::DimensionDataPacket>),
    DisconnectPacket(Box<<Self as ProtoVersionPackets>::DisconnectPacket>),
    EditorNetworkPacket(Box<<Self as ProtoVersionPackets>::EditorNetworkPacket>),
    EduUriResourcePacket(Box<<Self as ProtoVersionPackets>::EduUriResourcePacket>),
    EducationSettingsPacket(Box<<Self as ProtoVersionPackets>::EducationSettingsPacket>),
    EmoteListPacket(Box<<Self as ProtoVersionPackets>::EmoteListPacket>),
    EmotePacket(Box<<Self as ProtoVersionPackets>::EmotePacket>),
    FeatureRegistryPacket(Box<<Self as ProtoVersionPackets>::FeatureRegistryPacket>),
    GameRulesChangedPacket(Box<<Self as ProtoVersionPackets>::GameRulesChangedPacket>),
    GameTestRequestPacket(Box<<Self as ProtoVersionPackets>::GameTestRequestPacket>),
    GameTestResultsPacket(Box<<Self as ProtoVersionPackets>::GameTestResultsPacket>),
    GuiDataPickItemPacket(Box<<Self as ProtoVersionPackets>::GuiDataPickItemPacket>),
    HurtArmorPacket(Box<<Self as ProtoVersionPackets>::HurtArmorPacket>),
    InteractPacket(Box<<Self as ProtoVersionPackets>::InteractPacket>),
    InventoryContentPacket(Box<<Self as ProtoVersionPackets>::InventoryContentPacket>),
    InventorySlotPacket(Box<<Self as ProtoVersionPackets>::InventorySlotPacket>),
    InventoryTransactionPacket(Box<<Self as ProtoVersionPackets>::InventoryTransactionPacket>),
    ItemComponentPacket(Box<<Self as ProtoVersionPackets>::ItemComponentPacket>),
    ItemStackRequestPacket(Box<<Self as ProtoVersionPackets>::ItemStackRequestPacket>),
    ItemStackResponsePacket(Box<<Self as ProtoVersionPackets>::ItemStackResponsePacket>),
    JigsawStructureDataPacket(Box<<Self as ProtoVersionPackets>::JigsawStructureDataPacket>),
    LabTablePacket(Box<<Self as ProtoVersionPackets>::LabTablePacket>),
    LecternUpdatePacket(Box<<Self as ProtoVersionPackets>::LecternUpdatePacket>),
    LegacyTelemetryEventPacket(Box<<Self as ProtoVersionPackets>::LegacyTelemetryEventPacket>),
    LessonProgressPacket(Box<<Self as ProtoVersionPackets>::LessonProgressPacket>),
    LevelChunkPacket(Box<<Self as ProtoVersionPackets>::LevelChunkPacket>),
    LevelEventGenericPacket(Box<<Self as ProtoVersionPackets>::LevelEventGenericPacket>),
    LevelEventPacket(Box<<Self as ProtoVersionPackets>::LevelEventPacket>),
    LevelSoundEventPacket(Box<<Self as ProtoVersionPackets>::LevelSoundEventPacket>),
    LevelSoundEventV1Packet(Box<<Self as ProtoVersionPackets>::LevelSoundEventV1Packet>),
    LevelSoundEventV2Packet(Box<<Self as ProtoVersionPackets>::LevelSoundEventV2Packet>),
    LoginPacket(Box<<Self as ProtoVersionPackets>::LoginPacket>),
    MapCreateLockedCopyPacket(Box<<Self as ProtoVersionPackets>::MapCreateLockedCopyPacket>),
    MapInfoRequestPacket(Box<<Self as ProtoVersionPackets>::MapInfoRequestPacket>),
    MobArmorEquipmentPacket(Box<<Self as ProtoVersionPackets>::MobArmorEquipmentPacket>),
    MobEffectPacket(Box<<Self as ProtoVersionPackets>::MobEffectPacket>),
    MobEquipmentPacket(Box<<Self as ProtoVersionPackets>::MobEquipmentPacket>),
    ModalFormRequestPacket(Box<<Self as ProtoVersionPackets>::ModalFormRequestPacket>),
    ModalFormResponsePacket(Box<<Self as ProtoVersionPackets>::ModalFormResponsePacket>),
    MotionPredictionHintsPacket(Box<<Self as ProtoVersionPackets>::MotionPredictionHintsPacket>),
    MoveActorAbsolutePacket(Box<<Self as ProtoVersionPackets>::MoveActorAbsolutePacket>),
    MoveActorDeltaPacket(Box<<Self as ProtoVersionPackets>::MoveActorDeltaPacket>),
    MovePlayerPacket(Box<<Self as ProtoVersionPackets>::MovePlayerPacket>),
    MultiplayerSettingsPacket(Box<<Self as ProtoVersionPackets>::MultiplayerSettingsPacket>),
    NetworkChunkPublisherUpdatePacket(
        Box<<Self as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket>,
    ),
    NetworkSettingsPacket(Box<<Self as ProtoVersionPackets>::NetworkSettingsPacket>),
    NetworkStackLatencyPacket(Box<<Self as ProtoVersionPackets>::NetworkStackLatencyPacket>),
    NpcDialoguePacket(Box<<Self as ProtoVersionPackets>::NpcDialoguePacket>),
    NpcRequestPacket(Box<<Self as ProtoVersionPackets>::NpcRequestPacket>),
    OnScreenTextureAnimationPacket(
        Box<<Self as ProtoVersionPackets>::OnScreenTextureAnimationPacket>,
    ),
    OpenSignPacket(Box<<Self as ProtoVersionPackets>::OpenSignPacket>),
    PacketViolationWarningPacket(Box<<Self as ProtoVersionPackets>::PacketViolationWarningPacket>),
    PassengerJumpPacket(Box<<Self as ProtoVersionPackets>::PassengerJumpPacket>),
    PhotoTransferPacket(Box<<Self as ProtoVersionPackets>::PhotoTransferPacket>),
    PlaySoundPacket(Box<<Self as ProtoVersionPackets>::PlaySoundPacket>),
    PlayStatusPacket(Box<<Self as ProtoVersionPackets>::PlayStatusPacket>),
    PlayerActionPacket(Box<<Self as ProtoVersionPackets>::PlayerActionPacket>),
    PlayerArmorDamagePacket(Box<<Self as ProtoVersionPackets>::PlayerArmorDamagePacket>),
    PlayerAuthInputPacket(Box<<Self as ProtoVersionPackets>::PlayerAuthInputPacket>),
    PlayerEnchantOptionsPacket(Box<<Self as ProtoVersionPackets>::PlayerEnchantOptionsPacket>),
    PlayerFogPacket(Box<<Self as ProtoVersionPackets>::PlayerFogPacket>),
    PlayerHotbarPacket(Box<<Self as ProtoVersionPackets>::PlayerHotbarPacket>),
    PlayerInputPacket(Box<<Self as ProtoVersionPackets>::PlayerInputPacket>),
    PlayerListPacket(Box<<Self as ProtoVersionPackets>::PlayerListPacket>),
    PlayerSkinPacket(Box<<Self as ProtoVersionPackets>::PlayerSkinPacket>),
    PlayerStartItemCooldownPacket(
        Box<<Self as ProtoVersionPackets>::PlayerStartItemCooldownPacket>,
    ),
    PlayerToggleCrafterSlotRequestPacket(
        Box<<Self as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket>,
    ),
    PositionTrackingDBClientRequestPacket(
        Box<<Self as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket>,
    ),
    PositionTrackingDBServerBroadcastPacket(
        Box<<Self as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket>,
    ),
    PurchaseReceiptPacket(Box<<Self as ProtoVersionPackets>::PurchaseReceiptPacket>),
    RefreshEntitlementsPacket(Box<<Self as ProtoVersionPackets>::RefreshEntitlementsPacket>),
    RemoveActorPacket(Box<<Self as ProtoVersionPackets>::RemoveActorPacket>),
    RemoveObjectivePacket(Box<<Self as ProtoVersionPackets>::RemoveObjectivePacket>),
    RemoveVolumeEntityPacket(Box<<Self as ProtoVersionPackets>::RemoveVolumeEntityPacket>),
    RequestAbilityPacket(Box<<Self as ProtoVersionPackets>::RequestAbilityPacket>),
    RequestChunkRadiusPacket(Box<<Self as ProtoVersionPackets>::RequestChunkRadiusPacket>),
    RequestNetworkSettingsPacket(Box<<Self as ProtoVersionPackets>::RequestNetworkSettingsPacket>),
    RequestPermissionsPacket(Box<<Self as ProtoVersionPackets>::RequestPermissionsPacket>),
    ResourcePackChunkDataPacket(Box<<Self as ProtoVersionPackets>::ResourcePackChunkDataPacket>),
    ResourcePackChunkRequestPacket(
        Box<<Self as ProtoVersionPackets>::ResourcePackChunkRequestPacket>,
    ),
    ResourcePackClientResponsePacket(
        Box<<Self as ProtoVersionPackets>::ResourcePackClientResponsePacket>,
    ),
    ResourcePackDataInfoPacket(Box<<Self as ProtoVersionPackets>::ResourcePackDataInfoPacket>),
    ResourcePackStackPacket(Box<<Self as ProtoVersionPackets>::ResourcePackStackPacket>),
    ResourcePacksInfoPacket(Box<<Self as ProtoVersionPackets>::ResourcePacksInfoPacket>),
    RespawnPacket(Box<<Self as ProtoVersionPackets>::RespawnPacket>),
    ScriptMessagePacket(Box<<Self as ProtoVersionPackets>::ScriptMessagePacket>),
    ServerBoundDiagnosticsPacket(Box<<Self as ProtoVersionPackets>::ServerBoundDiagnosticsPacket>),
    ServerBoundLoadingScreenPacket(
        Box<<Self as ProtoVersionPackets>::ServerBoundLoadingScreenPacket>,
    ),
    ServerPlayerPostMovePositionPacket(
        Box<<Self as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket>,
    ),
    ServerSettingsRequestPacket(Box<<Self as ProtoVersionPackets>::ServerSettingsRequestPacket>),
    ServerSettingsResponsePacket(Box<<Self as ProtoVersionPackets>::ServerSettingsResponsePacket>),
    ServerStatsPacket(Box<<Self as ProtoVersionPackets>::ServerStatsPacket>),
    ServerToClientHandshakePacket(
        Box<<Self as ProtoVersionPackets>::ServerToClientHandshakePacket>,
    ),
    SetActorDataPacket(Box<<Self as ProtoVersionPackets>::SetActorDataPacket>),
    SetActorLinkPacket(Box<<Self as ProtoVersionPackets>::SetActorLinkPacket>),
    SetActorMotionPacket(Box<<Self as ProtoVersionPackets>::SetActorMotionPacket>),
    SetCommandsEnabledPacket(Box<<Self as ProtoVersionPackets>::SetCommandsEnabledPacket>),
    SetDefaultGameTypePacket(Box<<Self as ProtoVersionPackets>::SetDefaultGameTypePacket>),
    SetDifficultyPacket(Box<<Self as ProtoVersionPackets>::SetDifficultyPacket>),
    SetDisplayObjectivePacket(Box<<Self as ProtoVersionPackets>::SetDisplayObjectivePacket>),
    SetHealthPacket(Box<<Self as ProtoVersionPackets>::SetHealthPacket>),
    SetHudPacket(Box<<Self as ProtoVersionPackets>::SetHudPacket>),
    SetLastHurtByPacket(Box<<Self as ProtoVersionPackets>::SetLastHurtByPacket>),
    SetLocalPlayerAsInitializedPacket(
        Box<<Self as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket>,
    ),
    SetPlayerGameTypePacket(Box<<Self as ProtoVersionPackets>::SetPlayerGameTypePacket>),
    SetPlayerInventoryOptionsPacket(
        Box<<Self as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket>,
    ),
    SetScorePacket(Box<<Self as ProtoVersionPackets>::SetScorePacket>),
    SetScoreboardIdentityPacket(Box<<Self as ProtoVersionPackets>::SetScoreboardIdentityPacket>),
    SetSpawnPositionPacket(Box<<Self as ProtoVersionPackets>::SetSpawnPositionPacket>),
    SetTimePacket(Box<<Self as ProtoVersionPackets>::SetTimePacket>),
    SetTitlePacket(Box<<Self as ProtoVersionPackets>::SetTitlePacket>),
    SettingsCommandPacket(Box<<Self as ProtoVersionPackets>::SettingsCommandPacket>),
    ShowCreditsPacket(Box<<Self as ProtoVersionPackets>::ShowCreditsPacket>),
    ShowProfilePacket(Box<<Self as ProtoVersionPackets>::ShowProfilePacket>),
    ShowStoreOfferPacket(Box<<Self as ProtoVersionPackets>::ShowStoreOfferPacket>),
    SimpleEventPacket(Box<<Self as ProtoVersionPackets>::SimpleEventPacket>),
    SimulationTypePacket(Box<<Self as ProtoVersionPackets>::SimulationTypePacket>),
    SpawnExperienceOrbPacket(Box<<Self as ProtoVersionPackets>::SpawnExperienceOrbPacket>),
    SpawnParticleEffectPacket(Box<<Self as ProtoVersionPackets>::SpawnParticleEffectPacket>),
    StartGamePacket(Box<<Self as ProtoVersionPackets>::StartGamePacket>),
    StopSoundPacket(Box<<Self as ProtoVersionPackets>::StopSoundPacket>),
    StructureBlockUpdatePacket(Box<<Self as ProtoVersionPackets>::StructureBlockUpdatePacket>),
    StructureDataRequestPacket(Box<<Self as ProtoVersionPackets>::StructureDataRequestPacket>),
    StructureDataResponsePacket(Box<<Self as ProtoVersionPackets>::StructureDataResponsePacket>),
    SubChunkPacket(Box<<Self as ProtoVersionPackets>::SubChunkPacket>),
    SubChunkRequestPacket(Box<<Self as ProtoVersionPackets>::SubChunkRequestPacket>),
    SubClientLoginPacket(Box<<Self as ProtoVersionPackets>::SubClientLoginPacket>),
    SyncActorPropertyPacket(Box<<Self as ProtoVersionPackets>::SyncActorPropertyPacket>),
    TakeItemActorPacket(Box<<Self as ProtoVersionPackets>::TakeItemActorPacket>),
    TextPacket(Box<<Self as ProtoVersionPackets>::TextPacket>),
    TickingAreaLoadStatusPacket(Box<<Self as ProtoVersionPackets>::TickingAreaLoadStatusPacket>),
    ToastRequestPacket(Box<<Self as ProtoVersionPackets>::ToastRequestPacket>),
    TransferPlayerPacket(Box<<Self as ProtoVersionPackets>::TransferPlayerPacket>),
    TrimDataPacket(Box<<Self as ProtoVersionPackets>::TrimDataPacket>),
    UnlockedRecipesPacket(Box<<Self as ProtoVersionPackets>::UnlockedRecipesPacket>),
    UpdateAbilitiesPacket(Box<<Self as ProtoVersionPackets>::UpdateAbilitiesPacket>),
    UpdateAdventureSettingsPacket(
        Box<<Self as ProtoVersionPackets>::UpdateAdventureSettingsPacket>,
    ),
    UpdateAttributesPacket(Box<<Self as ProtoVersionPackets>::UpdateAttributesPacket>),
    UpdateBlockPacket(Box<<Self as ProtoVersionPackets>::UpdateBlockPacket>),
    UpdateBlockSyncedPacket(Box<<Self as ProtoVersionPackets>::UpdateBlockSyncedPacket>),
    UpdateClientInputLocksPacket(Box<<Self as ProtoVersionPackets>::UpdateClientInputLocksPacket>),
    UpdateEquipPacket(Box<<Self as ProtoVersionPackets>::UpdateEquipPacket>),
    UpdatePlayerGameTypePacket(Box<<Self as ProtoVersionPackets>::UpdatePlayerGameTypePacket>),
    UpdateSoftEnumPacket(Box<<Self as ProtoVersionPackets>::UpdateSoftEnumPacket>),
    UpdateSubChunkBlocksPacket(Box<<Self as ProtoVersionPackets>::UpdateSubChunkBlocksPacket>),
    UpdateTradePacket(Box<<Self as ProtoVersionPackets>::UpdateTradePacket>),
    Unknown(Box<nexus_protocol_codec::UnknownPacket>),
}
impl nexus_protocol_codec::Packets for V729 {
    #[inline]
    fn serialize<W: std::io::Write>(
        &self,
        header: &nexus_protocol_codec::PacketHeader,
        stream: &mut W,
    ) -> Result<(), nexus_protocol_codec::error::PacketCodecError> {
        <nexus_protocol_codec::PacketHeader as nexus_protocol_codec::ProtoCodec>::serialize(
            header, stream,
        )
        .map_err(nexus_protocol_codec::error::PacketCodecError::InvalidHeader)?;
        match self {
            V729::ActorEventPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ActorPickRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorPickRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AddActorPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddActorPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AddBehaviourTreePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddBehaviourTreePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AddItemActorPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddItemActorPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AddPaintingPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPaintingPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AddPlayerPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPlayerPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AddVolumeEntityPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddVolumeEntityPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AgentActionEventPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentActionEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AgentAnimationPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentAnimationPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AnimateEntityPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimateEntityPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AnimatePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimatePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AnvilDamagePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnvilDamagePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AutomationClientConnectPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AutomationClientConnectPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AvailableActorIdentifiersPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableActorIdentifiersPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AvailableCommandsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableCommandsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::AwardAchievementPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AwardAchievementPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::BiomeDefinitionListPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BiomeDefinitionListPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::BlockActorDataPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockActorDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::BlockEventPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::BlockPickRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockPickRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::BookEditPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BookEditPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::BossEventPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BossEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CameraAimAssistPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CameraInstructionPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraInstructionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CameraPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CameraPresetsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPresetsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CameraShakePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraShakePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ChangeDimensionPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeDimensionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ChangeMobPropertyPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeMobPropertyPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ChunkRadiusUpdatedPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChunkRadiusUpdatedPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ClientBoundCloseFormPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundCloseFormPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ClientBoundDebugRendererPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDebugRendererPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ClientBoundMapItemDataPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundMapItemDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ClientCacheBlobStatusPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheBlobStatusPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ClientCacheMissResponsePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheMissResponsePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ClientCacheStatusPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheStatusPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ClientToServerHandshakePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientToServerHandshakePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CodeBuilderPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CodeBuilderSourcePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderSourcePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CommandBlockUpdatePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandBlockUpdatePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CommandOutputPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandOutputPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CommandRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CompletedUsingItemPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CompletedUsingItemPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CompressedBiomeDefinitionListPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CompressedBiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CompressedBiomeDefinitionListPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CompressedBiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ContainerClosePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerClosePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ContainerOpenPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerOpenPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ContainerRegistryCleanupPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerRegistryCleanupPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ContainerSetDataPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerSetDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CorrectPlayerMovePredictionPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CorrectPlayerMovePredictionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CraftingDataPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CraftingDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CreatePhotoPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreatePhotoPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CreativeContentPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreativeContentPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::CurrentStructureFeaturePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CurrentStructureFeaturePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::DeathInfoPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DeathInfoPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::DebugInfoPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugInfoPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::DimensionDataPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DimensionDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::DisconnectPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DisconnectPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::EditorNetworkPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EditorNetworkPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::EduUriResourcePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EduUriResourcePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::EducationSettingsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EducationSettingsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::EmoteListPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmoteListPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::EmotePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmotePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::FeatureRegistryPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(FeatureRegistryPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::GameRulesChangedPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameRulesChangedPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::GameTestRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::GameTestResultsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestResultsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::GuiDataPickItemPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GuiDataPickItemPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::HurtArmorPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(HurtArmorPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::InteractPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InteractPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::InventoryContentPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryContentPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::InventorySlotPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventorySlotPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::InventoryTransactionPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryTransactionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ItemComponentPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemComponentPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ItemStackRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ItemStackResponsePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackResponsePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::JigsawStructureDataPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(JigsawStructureDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::LabTablePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LabTablePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::LecternUpdatePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LecternUpdatePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::LegacyTelemetryEventPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LegacyTelemetryEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::LessonProgressPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LessonProgressPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::LevelChunkPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelChunkPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::LevelEventGenericPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventGenericPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::LevelEventPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::LevelSoundEventPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::LevelSoundEventV1Packet(pk) => {
                match <<V729 as ProtoVersionPackets>::LevelSoundEventV1Packet as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventV1Packet),
                            packet_id: <<V729 as ProtoVersionPackets>::LevelSoundEventV1Packet as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::LevelSoundEventV2Packet(pk) => {
                match <<V729 as ProtoVersionPackets>::LevelSoundEventV2Packet as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventV2Packet),
                            packet_id: <<V729 as ProtoVersionPackets>::LevelSoundEventV2Packet as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::LoginPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LoginPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::MapCreateLockedCopyPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapCreateLockedCopyPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::MapInfoRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapInfoRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::MobArmorEquipmentPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobArmorEquipmentPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::MobEffectPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEffectPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::MobEquipmentPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEquipmentPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ModalFormRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ModalFormResponsePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormResponsePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::MotionPredictionHintsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MotionPredictionHintsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::MoveActorAbsolutePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorAbsolutePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::MoveActorDeltaPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorDeltaPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::MovePlayerPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovePlayerPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::MultiplayerSettingsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MultiplayerSettingsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::NetworkChunkPublisherUpdatePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkChunkPublisherUpdatePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::NetworkSettingsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkSettingsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::NetworkStackLatencyPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkStackLatencyPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::NpcDialoguePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcDialoguePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::NpcRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::OnScreenTextureAnimationPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OnScreenTextureAnimationPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::OpenSignPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OpenSignPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PacketViolationWarningPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PacketViolationWarningPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PassengerJumpPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PassengerJumpPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PassengerJumpPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PassengerJumpPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PhotoTransferPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PhotoTransferPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlaySoundPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlaySoundPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlayStatusPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayStatusPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlayerActionPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerActionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlayerArmorDamagePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerArmorDamagePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlayerAuthInputPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerAuthInputPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlayerEnchantOptionsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerEnchantOptionsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlayerFogPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerFogPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlayerHotbarPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerHotbarPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlayerInputPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlayerInputPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerInputPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerInputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlayerListPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerListPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlayerSkinPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerSkinPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlayerStartItemCooldownPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerStartItemCooldownPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PlayerToggleCrafterSlotRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PlayerToggleCrafterSlotRequestPacket
                            ),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PositionTrackingDBClientRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBClientRequestPacket
                            ),
                            packet_id: <<V729 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PositionTrackingDBServerBroadcastPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBServerBroadcastPacket
                            ),
                            packet_id: <<V729 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::PurchaseReceiptPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PurchaseReceiptPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::RefreshEntitlementsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RefreshEntitlementsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::RemoveActorPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveActorPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::RemoveObjectivePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveObjectivePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::RemoveVolumeEntityPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveVolumeEntityPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::RequestAbilityPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestAbilityPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::RequestChunkRadiusPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestChunkRadiusPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::RequestNetworkSettingsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestNetworkSettingsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::RequestPermissionsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestPermissionsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ResourcePackChunkDataPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ResourcePackChunkRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ResourcePackClientResponsePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackClientResponsePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ResourcePackDataInfoPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackDataInfoPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ResourcePackStackPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackStackPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ResourcePacksInfoPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePacksInfoPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::RespawnPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RespawnPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ScriptMessagePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ScriptMessagePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ServerBoundDiagnosticsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDiagnosticsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ServerBoundLoadingScreenPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundLoadingScreenPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ServerPlayerPostMovePositionPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPlayerPostMovePositionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ServerSettingsRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ServerSettingsResponsePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsResponsePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ServerStatsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStatsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ServerToClientHandshakePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerToClientHandshakePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetActorDataPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetActorLinkPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorLinkPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetActorMotionPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorMotionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetCommandsEnabledPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetCommandsEnabledPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetDefaultGameTypePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDefaultGameTypePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetDifficultyPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDifficultyPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetDisplayObjectivePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDisplayObjectivePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetHealthPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHealthPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetHudPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHudPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetLastHurtByPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLastHurtByPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetLocalPlayerAsInitializedPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLocalPlayerAsInitializedPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetPlayerGameTypePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerGameTypePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetPlayerInventoryOptionsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerInventoryOptionsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetScorePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScorePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetScoreboardIdentityPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScoreboardIdentityPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetSpawnPositionPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetSpawnPositionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetTimePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTimePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SetTitlePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTitlePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SettingsCommandPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SettingsCommandPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ShowCreditsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowCreditsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ShowProfilePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowProfilePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ShowStoreOfferPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowStoreOfferPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SimpleEventPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimpleEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SimulationTypePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimulationTypePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SpawnExperienceOrbPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnExperienceOrbPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SpawnParticleEffectPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnParticleEffectPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::StartGamePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StartGamePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::StopSoundPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StopSoundPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::StructureBlockUpdatePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureBlockUpdatePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::StructureDataRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::StructureDataResponsePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataResponsePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SubChunkPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SubChunkRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SubClientLoginPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubClientLoginPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::SyncActorPropertyPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncActorPropertyPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::TakeItemActorPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TakeItemActorPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::TextPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TextPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::TickingAreaLoadStatusPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TickingAreaLoadStatusPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::ToastRequestPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ToastRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::TransferPlayerPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TransferPlayerPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::TrimDataPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TrimDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::UnlockedRecipesPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UnlockedRecipesPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::UpdateAbilitiesPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAbilitiesPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::UpdateAdventureSettingsPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAdventureSettingsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::UpdateAttributesPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAttributesPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::UpdateBlockPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::UpdateBlockSyncedPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockSyncedPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::UpdateClientInputLocksPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientInputLocksPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::UpdateEquipPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateEquipPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::UpdatePlayerGameTypePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdatePlayerGameTypePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::UpdateSoftEnumPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSoftEnumPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::UpdateSubChunkBlocksPacket(pk) => {
                match <<V729 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSubChunkBlocksPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::UpdateTradePacket(pk) => {
                match <<V729 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateTradePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V729::Unknown(pk) => {
                stream
                    .write_all(pk.buf.as_ref())
                    .map_err(|e| nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                        packet_name: "Unknown",
                        packet_id: header.packet_id,
                        error: e.into(),
                    })?;
            }
        }
        Ok(())
    }
    #[inline]
    fn deserialize<R: std::io::Read>(
        stream: &mut R,
    ) -> Result<
        (Self, nexus_protocol_codec::PacketHeader),
        nexus_protocol_codec::error::PacketCodecError,
    > {
        let header =
            <nexus_protocol_codec::PacketHeader as nexus_protocol_codec::ProtoCodec>::deserialize(
                stream,
            )
            .map_err(nexus_protocol_codec::error::PacketCodecError::InvalidHeader)?;
        let packet = match header.packet_id {
            <<V729 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ActorEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ActorPickRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorPickRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AddActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddActorPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AddBehaviourTreePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddBehaviourTreePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AddItemActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddItemActorPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AddPaintingPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPaintingPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AddPlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPlayerPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AddVolumeEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddVolumeEntityPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AgentActionEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentActionEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AgentAnimationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentAnimationPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AnimateEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimateEntityPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AnimatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimatePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AnvilDamagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnvilDamagePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AutomationClientConnectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AutomationClientConnectPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AvailableActorIdentifiersPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableActorIdentifiersPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AvailableCommandsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableCommandsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::AwardAchievementPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AwardAchievementPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::BiomeDefinitionListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BiomeDefinitionListPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::BlockActorDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockActorDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::BlockEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::BlockPickRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockPickRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::BookEditPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BookEditPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::BossEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BossEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CameraAimAssistPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CameraInstructionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraInstructionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CameraPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CameraPresetsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPresetsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CameraShakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraShakePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ChangeDimensionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeDimensionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ChangeMobPropertyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeMobPropertyPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ChunkRadiusUpdatedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChunkRadiusUpdatedPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ClientBoundCloseFormPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundCloseFormPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ClientBoundDebugRendererPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDebugRendererPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ClientBoundMapItemDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundMapItemDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ClientCacheBlobStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheBlobStatusPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ClientCacheMissResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheMissResponsePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ClientCacheStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheStatusPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ClientToServerHandshakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientToServerHandshakePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CodeBuilderPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CodeBuilderSourcePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderSourcePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CommandBlockUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandBlockUpdatePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CommandOutputPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandOutputPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CommandRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CompletedUsingItemPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CompletedUsingItemPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CompressedBiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CompressedBiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CompressedBiomeDefinitionListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CompressedBiomeDefinitionListPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CompressedBiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ContainerClosePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerClosePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ContainerOpenPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerOpenPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ContainerRegistryCleanupPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerRegistryCleanupPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ContainerSetDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerSetDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CorrectPlayerMovePredictionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CorrectPlayerMovePredictionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CraftingDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CraftingDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CreatePhotoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreatePhotoPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CreativeContentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreativeContentPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::CurrentStructureFeaturePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CurrentStructureFeaturePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::DeathInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DeathInfoPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::DebugInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugInfoPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::DimensionDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DimensionDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::DisconnectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DisconnectPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::EditorNetworkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EditorNetworkPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::EduUriResourcePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EduUriResourcePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::EducationSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EducationSettingsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::EmoteListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmoteListPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::EmotePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmotePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::FeatureRegistryPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(FeatureRegistryPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::GameRulesChangedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameRulesChangedPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::GameTestRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::GameTestResultsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestResultsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::GuiDataPickItemPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GuiDataPickItemPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::HurtArmorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(HurtArmorPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::InteractPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InteractPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::InventoryContentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryContentPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::InventorySlotPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventorySlotPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::InventoryTransactionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryTransactionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ItemComponentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemComponentPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ItemStackRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ItemStackResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackResponsePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::JigsawStructureDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(JigsawStructureDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::LabTablePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LabTablePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::LecternUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LecternUpdatePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::LegacyTelemetryEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LegacyTelemetryEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::LessonProgressPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LessonProgressPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::LevelChunkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelChunkPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::LevelEventGenericPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventGenericPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::LevelEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::LevelSoundEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::LevelSoundEventV1Packet as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::LevelSoundEventV1Packet as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::LevelSoundEventV1Packet(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventV1Packet),
                            packet_id: <<V729 as ProtoVersionPackets>::LevelSoundEventV1Packet as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::LevelSoundEventV2Packet as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::LevelSoundEventV2Packet as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::LevelSoundEventV2Packet(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventV2Packet),
                            packet_id: <<V729 as ProtoVersionPackets>::LevelSoundEventV2Packet as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::LoginPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LoginPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::MapCreateLockedCopyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapCreateLockedCopyPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::MapInfoRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapInfoRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::MobArmorEquipmentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobArmorEquipmentPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::MobEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEffectPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::MobEquipmentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEquipmentPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ModalFormRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ModalFormResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormResponsePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::MotionPredictionHintsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MotionPredictionHintsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::MoveActorAbsolutePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorAbsolutePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::MoveActorDeltaPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorDeltaPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::MovePlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovePlayerPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::MultiplayerSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MultiplayerSettingsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::NetworkChunkPublisherUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkChunkPublisherUpdatePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::NetworkSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkSettingsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::NetworkStackLatencyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkStackLatencyPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::NpcDialoguePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcDialoguePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::NpcRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::OnScreenTextureAnimationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OnScreenTextureAnimationPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::OpenSignPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OpenSignPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PacketViolationWarningPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PacketViolationWarningPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PassengerJumpPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PassengerJumpPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PassengerJumpPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PassengerJumpPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PassengerJumpPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PhotoTransferPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PhotoTransferPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlaySoundPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlaySoundPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlayStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayStatusPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlayerActionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerActionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlayerArmorDamagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerArmorDamagePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlayerAuthInputPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerAuthInputPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlayerEnchantOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerEnchantOptionsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlayerFogPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerFogPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlayerHotbarPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerHotbarPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlayerInputPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlayerInputPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlayerInputPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerInputPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerInputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlayerListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerListPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlayerSkinPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerSkinPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlayerStartItemCooldownPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerStartItemCooldownPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PlayerToggleCrafterSlotRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PlayerToggleCrafterSlotRequestPacket
                            ),
                            packet_id: <<V729 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PositionTrackingDBClientRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBClientRequestPacket
                            ),
                            packet_id: <<V729 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PositionTrackingDBServerBroadcastPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBServerBroadcastPacket
                            ),
                            packet_id: <<V729 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::PurchaseReceiptPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PurchaseReceiptPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::RefreshEntitlementsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RefreshEntitlementsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::RemoveActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveActorPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::RemoveObjectivePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveObjectivePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::RemoveVolumeEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveVolumeEntityPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::RequestAbilityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestAbilityPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::RequestChunkRadiusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestChunkRadiusPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::RequestNetworkSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestNetworkSettingsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::RequestPermissionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestPermissionsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ResourcePackChunkDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ResourcePackChunkRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ResourcePackClientResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackClientResponsePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ResourcePackDataInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackDataInfoPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ResourcePackStackPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackStackPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ResourcePacksInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePacksInfoPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::RespawnPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RespawnPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ScriptMessagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ScriptMessagePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ServerBoundDiagnosticsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDiagnosticsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ServerBoundLoadingScreenPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundLoadingScreenPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ServerPlayerPostMovePositionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPlayerPostMovePositionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ServerSettingsRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ServerSettingsResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsResponsePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ServerStatsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStatsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ServerToClientHandshakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerToClientHandshakePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetActorDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetActorLinkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorLinkPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetActorMotionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorMotionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetCommandsEnabledPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetCommandsEnabledPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetDefaultGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDefaultGameTypePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetDifficultyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDifficultyPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetDisplayObjectivePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDisplayObjectivePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetHealthPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHealthPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetHudPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHudPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetLastHurtByPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLastHurtByPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetLocalPlayerAsInitializedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLocalPlayerAsInitializedPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetPlayerGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerGameTypePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetPlayerInventoryOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerInventoryOptionsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetScorePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScorePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetScoreboardIdentityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScoreboardIdentityPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetSpawnPositionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetSpawnPositionPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetTimePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTimePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SetTitlePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTitlePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SettingsCommandPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SettingsCommandPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ShowCreditsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowCreditsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ShowProfilePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowProfilePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ShowStoreOfferPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowStoreOfferPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SimpleEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimpleEventPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SimulationTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimulationTypePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SpawnExperienceOrbPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnExperienceOrbPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SpawnParticleEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnParticleEffectPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::StartGamePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StartGamePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::StopSoundPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StopSoundPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::StructureBlockUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureBlockUpdatePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::StructureDataRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::StructureDataResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataResponsePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SubChunkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SubChunkRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SubClientLoginPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubClientLoginPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::SyncActorPropertyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncActorPropertyPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::TakeItemActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TakeItemActorPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::TextPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TextPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::TickingAreaLoadStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TickingAreaLoadStatusPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::ToastRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ToastRequestPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::TransferPlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TransferPlayerPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::TrimDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TrimDataPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::UnlockedRecipesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UnlockedRecipesPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::UpdateAbilitiesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAbilitiesPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::UpdateAdventureSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAdventureSettingsPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::UpdateAttributesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAttributesPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::UpdateBlockPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::UpdateBlockSyncedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockSyncedPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::UpdateClientInputLocksPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientInputLocksPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::UpdateEquipPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateEquipPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::UpdatePlayerGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdatePlayerGameTypePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::UpdateSoftEnumPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSoftEnumPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::UpdateSubChunkBlocksPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSubChunkBlocksPacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V729 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V729 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V729::UpdateTradePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateTradePacket),
                            packet_id: <<V729 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            unknown => {
                let mut buf = Vec::new();
                stream
                    .read_to_end(&mut buf)
                    .map_err(|e| nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                        packet_name: "Unknown",
                        packet_id: header.packet_id,
                        error: e.into(),
                    })?;
                V729::Unknown(
                    Box::new(nexus_protocol_codec::UnknownPacket {
                        id: unknown,
                        buf: buf.into_boxed_slice(),
                    }),
                )
            }
        };
        Ok((packet, header))
    }
    #[inline]
    fn size_hint(&self, header: &nexus_protocol_codec::PacketHeader) -> usize {
        <nexus_protocol_codec::PacketHeader as nexus_protocol_codec::ProtoCodec>::size_hint(
            header,
        )
            + match self {
                V729::ActorEventPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ActorPickRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AddActorPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AddBehaviourTreePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AddItemActorPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AddPaintingPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AddPlayerPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AddVolumeEntityPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AgentActionEventPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AgentAnimationPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AnimateEntityPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AnimatePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AnvilDamagePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AutomationClientConnectPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AvailableActorIdentifiersPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AvailableCommandsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::AwardAchievementPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::BiomeDefinitionListPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::BlockActorDataPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::BlockEventPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::BlockPickRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::BookEditPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::BossEventPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CameraAimAssistPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CameraInstructionPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CameraPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CameraPresetsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CameraShakePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ChangeDimensionPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ChangeMobPropertyPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ChunkRadiusUpdatedPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ClientBoundCloseFormPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ClientBoundDebugRendererPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ClientBoundMapItemDataPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ClientCacheBlobStatusPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ClientCacheMissResponsePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ClientCacheStatusPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ClientToServerHandshakePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CodeBuilderPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CodeBuilderSourcePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CommandBlockUpdatePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CommandOutputPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CommandRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CompletedUsingItemPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CompressedBiomeDefinitionListPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CompressedBiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ContainerClosePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ContainerOpenPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ContainerRegistryCleanupPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ContainerSetDataPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CorrectPlayerMovePredictionPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CraftingDataPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CreatePhotoPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CreativeContentPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::CurrentStructureFeaturePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::DeathInfoPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::DebugInfoPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::DimensionDataPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::DisconnectPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::EditorNetworkPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::EduUriResourcePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::EducationSettingsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::EmoteListPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::EmotePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::FeatureRegistryPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::GameRulesChangedPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::GameTestRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::GameTestResultsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::GuiDataPickItemPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::HurtArmorPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::InteractPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::InventoryContentPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::InventorySlotPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::InventoryTransactionPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ItemComponentPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ItemStackRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ItemStackResponsePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::JigsawStructureDataPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::LabTablePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::LecternUpdatePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::LegacyTelemetryEventPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::LessonProgressPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::LevelChunkPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::LevelEventGenericPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::LevelEventPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::LevelSoundEventPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::LevelSoundEventV1Packet(pk) => {
                    <<V729 as ProtoVersionPackets>::LevelSoundEventV1Packet as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::LevelSoundEventV2Packet(pk) => {
                    <<V729 as ProtoVersionPackets>::LevelSoundEventV2Packet as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::LoginPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::MapCreateLockedCopyPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::MapInfoRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::MobArmorEquipmentPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::MobEffectPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::MobEquipmentPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ModalFormRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ModalFormResponsePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::MotionPredictionHintsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::MoveActorAbsolutePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::MoveActorDeltaPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::MovePlayerPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::MultiplayerSettingsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::NetworkChunkPublisherUpdatePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::NetworkSettingsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::NetworkStackLatencyPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::NpcDialoguePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::NpcRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::OnScreenTextureAnimationPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::OpenSignPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PacketViolationWarningPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PassengerJumpPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PassengerJumpPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PhotoTransferPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlaySoundPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlayStatusPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlayerActionPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlayerArmorDamagePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlayerAuthInputPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlayerEnchantOptionsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlayerFogPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlayerHotbarPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlayerInputPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlayerInputPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlayerListPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlayerSkinPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlayerStartItemCooldownPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PlayerToggleCrafterSlotRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PositionTrackingDBClientRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PositionTrackingDBServerBroadcastPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::PurchaseReceiptPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::RefreshEntitlementsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::RemoveActorPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::RemoveObjectivePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::RemoveVolumeEntityPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::RequestAbilityPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::RequestChunkRadiusPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::RequestNetworkSettingsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::RequestPermissionsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ResourcePackChunkDataPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ResourcePackChunkRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ResourcePackClientResponsePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ResourcePackDataInfoPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ResourcePackStackPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ResourcePacksInfoPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::RespawnPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ScriptMessagePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ServerBoundDiagnosticsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ServerBoundLoadingScreenPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ServerPlayerPostMovePositionPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ServerSettingsRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ServerSettingsResponsePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ServerStatsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ServerToClientHandshakePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetActorDataPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetActorLinkPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetActorMotionPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetCommandsEnabledPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetDefaultGameTypePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetDifficultyPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetDisplayObjectivePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetHealthPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetHudPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetLastHurtByPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetLocalPlayerAsInitializedPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetPlayerGameTypePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetPlayerInventoryOptionsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetScorePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetScoreboardIdentityPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetSpawnPositionPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetTimePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SetTitlePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SettingsCommandPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ShowCreditsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ShowProfilePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ShowStoreOfferPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SimpleEventPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SimulationTypePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SpawnExperienceOrbPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SpawnParticleEffectPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::StartGamePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::StopSoundPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::StructureBlockUpdatePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::StructureDataRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::StructureDataResponsePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SubChunkPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SubChunkRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SubClientLoginPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::SyncActorPropertyPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::TakeItemActorPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::TextPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::TickingAreaLoadStatusPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::ToastRequestPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::TransferPlayerPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::TrimDataPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::UnlockedRecipesPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::UpdateAbilitiesPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::UpdateAdventureSettingsPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::UpdateAttributesPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::UpdateBlockPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::UpdateBlockSyncedPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::UpdateClientInputLocksPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::UpdateEquipPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::UpdatePlayerGameTypePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::UpdateSoftEnumPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::UpdateSubChunkBlocksPacket(pk) => {
                    <<V729 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::UpdateTradePacket(pk) => {
                    <<V729 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V729::Unknown(pk) => pk.buf.len(),
            }
    }
    #[inline]
    fn id(&self) -> u16 {
        match self {
            V729::ActorEventPacket(_) => {
                <<V729 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ActorPickRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AddActorPacket(_) => {
                <<V729 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AddBehaviourTreePacket(_) => {
                <<V729 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AddItemActorPacket(_) => {
                <<V729 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AddPaintingPacket(_) => {
                <<V729 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AddPlayerPacket(_) => {
                <<V729 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AddVolumeEntityPacket(_) => {
                <<V729 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AgentActionEventPacket(_) => {
                <<V729 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AgentAnimationPacket(_) => {
                <<V729 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AnimateEntityPacket(_) => {
                <<V729 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AnimatePacket(_) => {
                <<V729 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AnvilDamagePacket(_) => {
                <<V729 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AutomationClientConnectPacket(_) => {
                <<V729 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AvailableActorIdentifiersPacket(_) => {
                <<V729 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AvailableCommandsPacket(_) => {
                <<V729 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::AwardAchievementPacket(_) => {
                <<V729 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::BiomeDefinitionListPacket(_) => {
                <<V729 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::BlockActorDataPacket(_) => {
                <<V729 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::BlockEventPacket(_) => {
                <<V729 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::BlockPickRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::BookEditPacket(_) => {
                <<V729 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::BossEventPacket(_) => {
                <<V729 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CameraAimAssistPacket(_) => {
                <<V729 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CameraInstructionPacket(_) => {
                <<V729 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CameraPacket(_) => {
                <<V729 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CameraPresetsPacket(_) => {
                <<V729 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CameraShakePacket(_) => {
                <<V729 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ChangeDimensionPacket(_) => {
                <<V729 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ChangeMobPropertyPacket(_) => {
                <<V729 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ChunkRadiusUpdatedPacket(_) => {
                <<V729 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ClientBoundCloseFormPacket(_) => {
                <<V729 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ClientBoundDebugRendererPacket(_) => {
                <<V729 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ClientBoundMapItemDataPacket(_) => {
                <<V729 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ClientCacheBlobStatusPacket(_) => {
                <<V729 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ClientCacheMissResponsePacket(_) => {
                <<V729 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ClientCacheStatusPacket(_) => {
                <<V729 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ClientToServerHandshakePacket(_) => {
                <<V729 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CodeBuilderPacket(_) => {
                <<V729 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CodeBuilderSourcePacket(_) => {
                <<V729 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CommandBlockUpdatePacket(_) => {
                <<V729 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CommandOutputPacket(_) => {
                <<V729 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CommandRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CompletedUsingItemPacket(_) => {
                <<V729 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CompressedBiomeDefinitionListPacket(_) => {
                <<V729 as ProtoVersionPackets>::CompressedBiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ContainerClosePacket(_) => {
                <<V729 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ContainerOpenPacket(_) => {
                <<V729 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ContainerRegistryCleanupPacket(_) => {
                <<V729 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ContainerSetDataPacket(_) => {
                <<V729 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CorrectPlayerMovePredictionPacket(_) => {
                <<V729 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CraftingDataPacket(_) => {
                <<V729 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CreatePhotoPacket(_) => {
                <<V729 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CreativeContentPacket(_) => {
                <<V729 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::CurrentStructureFeaturePacket(_) => {
                <<V729 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::DeathInfoPacket(_) => {
                <<V729 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::DebugInfoPacket(_) => {
                <<V729 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::DimensionDataPacket(_) => {
                <<V729 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::DisconnectPacket(_) => {
                <<V729 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::EditorNetworkPacket(_) => {
                <<V729 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::EduUriResourcePacket(_) => {
                <<V729 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::EducationSettingsPacket(_) => {
                <<V729 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::EmoteListPacket(_) => {
                <<V729 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::EmotePacket(_) => {
                <<V729 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::FeatureRegistryPacket(_) => {
                <<V729 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::GameRulesChangedPacket(_) => {
                <<V729 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::GameTestRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::GameTestResultsPacket(_) => {
                <<V729 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::GuiDataPickItemPacket(_) => {
                <<V729 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::HurtArmorPacket(_) => {
                <<V729 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::InteractPacket(_) => {
                <<V729 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::InventoryContentPacket(_) => {
                <<V729 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::InventorySlotPacket(_) => {
                <<V729 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::InventoryTransactionPacket(_) => {
                <<V729 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ItemComponentPacket(_) => {
                <<V729 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ItemStackRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ItemStackResponsePacket(_) => {
                <<V729 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::JigsawStructureDataPacket(_) => {
                <<V729 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::LabTablePacket(_) => {
                <<V729 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::LecternUpdatePacket(_) => {
                <<V729 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::LegacyTelemetryEventPacket(_) => {
                <<V729 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::LessonProgressPacket(_) => {
                <<V729 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::LevelChunkPacket(_) => {
                <<V729 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::LevelEventGenericPacket(_) => {
                <<V729 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::LevelEventPacket(_) => {
                <<V729 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::LevelSoundEventPacket(_) => {
                <<V729 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::LevelSoundEventV1Packet(_) => {
                <<V729 as ProtoVersionPackets>::LevelSoundEventV1Packet as nexus_protocol_codec::Packet>::ID
            }
            V729::LevelSoundEventV2Packet(_) => {
                <<V729 as ProtoVersionPackets>::LevelSoundEventV2Packet as nexus_protocol_codec::Packet>::ID
            }
            V729::LoginPacket(_) => {
                <<V729 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::MapCreateLockedCopyPacket(_) => {
                <<V729 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::MapInfoRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::MobArmorEquipmentPacket(_) => {
                <<V729 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::MobEffectPacket(_) => {
                <<V729 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::MobEquipmentPacket(_) => {
                <<V729 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ModalFormRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ModalFormResponsePacket(_) => {
                <<V729 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::MotionPredictionHintsPacket(_) => {
                <<V729 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::MoveActorAbsolutePacket(_) => {
                <<V729 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::MoveActorDeltaPacket(_) => {
                <<V729 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::MovePlayerPacket(_) => {
                <<V729 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::MultiplayerSettingsPacket(_) => {
                <<V729 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::NetworkChunkPublisherUpdatePacket(_) => {
                <<V729 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::NetworkSettingsPacket(_) => {
                <<V729 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::NetworkStackLatencyPacket(_) => {
                <<V729 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::NpcDialoguePacket(_) => {
                <<V729 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::NpcRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::OnScreenTextureAnimationPacket(_) => {
                <<V729 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::OpenSignPacket(_) => {
                <<V729 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PacketViolationWarningPacket(_) => {
                <<V729 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PassengerJumpPacket(_) => {
                <<V729 as ProtoVersionPackets>::PassengerJumpPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PhotoTransferPacket(_) => {
                <<V729 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlaySoundPacket(_) => {
                <<V729 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlayStatusPacket(_) => {
                <<V729 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlayerActionPacket(_) => {
                <<V729 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlayerArmorDamagePacket(_) => {
                <<V729 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlayerAuthInputPacket(_) => {
                <<V729 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlayerEnchantOptionsPacket(_) => {
                <<V729 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlayerFogPacket(_) => {
                <<V729 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlayerHotbarPacket(_) => {
                <<V729 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlayerInputPacket(_) => {
                <<V729 as ProtoVersionPackets>::PlayerInputPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlayerListPacket(_) => {
                <<V729 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlayerSkinPacket(_) => {
                <<V729 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlayerStartItemCooldownPacket(_) => {
                <<V729 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PlayerToggleCrafterSlotRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PositionTrackingDBClientRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PositionTrackingDBServerBroadcastPacket(_) => {
                <<V729 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::PurchaseReceiptPacket(_) => {
                <<V729 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::RefreshEntitlementsPacket(_) => {
                <<V729 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::RemoveActorPacket(_) => {
                <<V729 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::RemoveObjectivePacket(_) => {
                <<V729 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::RemoveVolumeEntityPacket(_) => {
                <<V729 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::RequestAbilityPacket(_) => {
                <<V729 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::RequestChunkRadiusPacket(_) => {
                <<V729 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::RequestNetworkSettingsPacket(_) => {
                <<V729 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::RequestPermissionsPacket(_) => {
                <<V729 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ResourcePackChunkDataPacket(_) => {
                <<V729 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ResourcePackChunkRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ResourcePackClientResponsePacket(_) => {
                <<V729 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ResourcePackDataInfoPacket(_) => {
                <<V729 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ResourcePackStackPacket(_) => {
                <<V729 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ResourcePacksInfoPacket(_) => {
                <<V729 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::RespawnPacket(_) => {
                <<V729 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ScriptMessagePacket(_) => {
                <<V729 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ServerBoundDiagnosticsPacket(_) => {
                <<V729 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ServerBoundLoadingScreenPacket(_) => {
                <<V729 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ServerPlayerPostMovePositionPacket(_) => {
                <<V729 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ServerSettingsRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ServerSettingsResponsePacket(_) => {
                <<V729 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ServerStatsPacket(_) => {
                <<V729 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ServerToClientHandshakePacket(_) => {
                <<V729 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetActorDataPacket(_) => {
                <<V729 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetActorLinkPacket(_) => {
                <<V729 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetActorMotionPacket(_) => {
                <<V729 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetCommandsEnabledPacket(_) => {
                <<V729 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetDefaultGameTypePacket(_) => {
                <<V729 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetDifficultyPacket(_) => {
                <<V729 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetDisplayObjectivePacket(_) => {
                <<V729 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetHealthPacket(_) => {
                <<V729 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetHudPacket(_) => {
                <<V729 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetLastHurtByPacket(_) => {
                <<V729 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetLocalPlayerAsInitializedPacket(_) => {
                <<V729 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetPlayerGameTypePacket(_) => {
                <<V729 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetPlayerInventoryOptionsPacket(_) => {
                <<V729 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetScorePacket(_) => {
                <<V729 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetScoreboardIdentityPacket(_) => {
                <<V729 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetSpawnPositionPacket(_) => {
                <<V729 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetTimePacket(_) => {
                <<V729 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SetTitlePacket(_) => {
                <<V729 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SettingsCommandPacket(_) => {
                <<V729 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ShowCreditsPacket(_) => {
                <<V729 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ShowProfilePacket(_) => {
                <<V729 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ShowStoreOfferPacket(_) => {
                <<V729 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SimpleEventPacket(_) => {
                <<V729 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SimulationTypePacket(_) => {
                <<V729 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SpawnExperienceOrbPacket(_) => {
                <<V729 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SpawnParticleEffectPacket(_) => {
                <<V729 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::StartGamePacket(_) => {
                <<V729 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::StopSoundPacket(_) => {
                <<V729 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::StructureBlockUpdatePacket(_) => {
                <<V729 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::StructureDataRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::StructureDataResponsePacket(_) => {
                <<V729 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SubChunkPacket(_) => {
                <<V729 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SubChunkRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SubClientLoginPacket(_) => {
                <<V729 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::SyncActorPropertyPacket(_) => {
                <<V729 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::TakeItemActorPacket(_) => {
                <<V729 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::TextPacket(_) => {
                <<V729 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::TickingAreaLoadStatusPacket(_) => {
                <<V729 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::ToastRequestPacket(_) => {
                <<V729 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::TransferPlayerPacket(_) => {
                <<V729 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::TrimDataPacket(_) => {
                <<V729 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::UnlockedRecipesPacket(_) => {
                <<V729 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::UpdateAbilitiesPacket(_) => {
                <<V729 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::UpdateAdventureSettingsPacket(_) => {
                <<V729 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::UpdateAttributesPacket(_) => {
                <<V729 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::UpdateBlockPacket(_) => {
                <<V729 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::UpdateBlockSyncedPacket(_) => {
                <<V729 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::UpdateClientInputLocksPacket(_) => {
                <<V729 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::UpdateEquipPacket(_) => {
                <<V729 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::UpdatePlayerGameTypePacket(_) => {
                <<V729 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::UpdateSoftEnumPacket(_) => {
                <<V729 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::UpdateSubChunkBlocksPacket(_) => {
                <<V729 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID
            }
            V729::UpdateTradePacket(_) => {
                <<V729 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID
            }
            V729::Unknown(pk) => pk.id,
        }
    }
}
impl ProtoVersionPackets for V729 {
    type ActorEventPacket = nexus_protocol_v662::packets::ActorEventPacket<Self>;
    type ActorPickRequestPacket = nexus_protocol_v662::packets::ActorPickRequestPacket;
    type AddActorPacket = nexus_protocol_v662::packets::AddActorPacket<Self>;
    type AddBehaviourTreePacket = nexus_protocol_v662::packets::AddBehaviourTreePacket;
    type AddItemActorPacket = nexus_protocol_v662::packets::AddItemActorPacket<Self>;
    type AddPaintingPacket = nexus_protocol_v662::packets::AddPaintingPacket<Self>;
    type AddPlayerPacket = nexus_protocol_v662::packets::AddPlayerPacket<Self>;
    type AddVolumeEntityPacket = nexus_protocol_v662::packets::AddVolumeEntityPacket<Self>;
    type AgentActionEventPacket =
        nexus_protocol_v662::packets::AgentActionEventPacket<Self>;
    type AgentAnimationPacket = nexus_protocol_v662::packets::AgentAnimationPacket<Self>;
    type AnimateEntityPacket = nexus_protocol_v662::packets::AnimateEntityPacket<Self>;
    type AnimatePacket = nexus_protocol_v662::packets::AnimatePacket<Self>;
    type AnvilDamagePacket = nexus_protocol_v662::packets::AnvilDamagePacket<Self>;
    type AutomationClientConnectPacket =
        nexus_protocol_v662::packets::AutomationClientConnectPacket<Self>;
    type AvailableActorIdentifiersPacket =
        nexus_protocol_v662::packets::AvailableActorIdentifiersPacket;
    type AvailableCommandsPacket =
        nexus_protocol_v662::packets::AvailableCommandsPacket<Self>;
    type AwardAchievementPacket = nexus_protocol_v685::packets::AwardAchievementPacket;
    type BiomeDefinitionListPacket =
        nexus_protocol_v662::packets::BiomeDefinitionListPacket;
    type BlockActorDataPacket = nexus_protocol_v662::packets::BlockActorDataPacket<Self>;
    type BlockEventPacket = nexus_protocol_v662::packets::BlockEventPacket<Self>;
    type BlockPickRequestPacket =
        nexus_protocol_v662::packets::BlockPickRequestPacket<Self>;
    type BookEditPacket = nexus_protocol_v662::packets::BookEditPacket<Self>;
    type BossEventPacket = nexus_protocol_v662::packets::BossEventPacket<Self>;
    type CameraAimAssistActorPriorityPacket = ();
    type CameraAimAssistInstructionPacket = ();
    type CameraAimAssistPacket = crate::packets::CameraAimAssistPacket<Self>;
    type CameraAimAssistPresetsPacket = ();
    type CameraInstructionPacket =
        nexus_protocol_v712::packets::CameraInstructionPacket<Self>;
    type CameraPacket = nexus_protocol_v662::packets::CameraPacket<Self>;
    type CameraPresetsPacket = nexus_protocol_v662::packets::CameraPresetsPacket<Self>;
    type CameraShakePacket = nexus_protocol_v662::packets::CameraShakePacket<Self>;
    type CameraSplinePacket = ();
    type ChangeDimensionPacket = nexus_protocol_v712::packets::ChangeDimensionPacket;
    type ChangeMobPropertyPacket =
        nexus_protocol_v662::packets::ChangeMobPropertyPacket<Self>;
    type ChatPacket = ();
    type ChunkRadiusUpdatedPacket = nexus_protocol_v662::packets::ChunkRadiusUpdatedPacket;
    type ClientBoundAttributeLayerSyncPacket = ();
    type ClientBoundCloseFormPacket =
        nexus_protocol_v686::packets::ClientBoundCloseFormPacket;
    type ClientBoundControlSchemeSetPacket = ();
    type ClientBoundDataDrivenUICloseAllScreensPacket = ();
    type ClientBoundDataDrivenUICloseScreenPacket = ();
    type ClientBoundDataDrivenUIReloadPacket = ();
    type ClientBoundDataDrivenUIShowScreenPacket = ();
    type ClientBoundDataStorePacket = ();
    type ClientBoundDebugRendererPacket =
        nexus_protocol_v671::packets::ClientBoundDebugRendererPacket;
    type ClientBoundMapItemDataPacket =
        nexus_protocol_v662::packets::ClientBoundMapItemDataPacket<Self>;
    type ClientBoundMatchmakingStatePacket = ();
    type ClientBoundMusicPlaybackFailurePacket = ();
    type ClientBoundOnlineMusicPlaybackResponsePacket = ();
    type ClientBoundPlayAudioContentPacket = ();
    type ClientBoundStonecutterSetRecipePacket = ();
    type ClientBoundTextureShiftPacket = ();
    type ClientBoundUpdateSoundDataPacket = ();
    type ClientCacheBlobStatusPacket =
        nexus_protocol_v662::packets::ClientCacheBlobStatusPacket;
    type ClientCacheMissResponsePacket =
        nexus_protocol_v662::packets::ClientCacheMissResponsePacket;
    type ClientCacheStatusPacket = nexus_protocol_v662::packets::ClientCacheStatusPacket;
    type ClientToServerHandshakePacket =
        nexus_protocol_v662::packets::ClientToServerHandshakePacket;
    type CodeBuilderPacket = nexus_protocol_v662::packets::CodeBuilderPacket;
    type CodeBuilderSourcePacket =
        nexus_protocol_v685::packets::CodeBuilderSourcePacket<Self>;
    type CommandBlockUpdatePacket =
        nexus_protocol_v662::packets::CommandBlockUpdatePacket<Self>;
    type CommandOutputPacket = nexus_protocol_v662::packets::CommandOutputPacket<Self>;
    type CommandRequestPacket = nexus_protocol_v662::packets::CommandRequestPacket<Self>;
    type CompletedUsingItemPacket =
        nexus_protocol_v662::packets::CompletedUsingItemPacket<Self>;
    type CompressedBiomeDefinitionListPacket =
        nexus_protocol_v662::packets::CompressedBiomeDefinitionListPacket;
    type ContainerClosePacket = nexus_protocol_v685::packets::ContainerClosePacket<Self>;
    type ContainerOpenPacket = nexus_protocol_v662::packets::ContainerOpenPacket<Self>;
    type ContainerRegistryCleanupPacket = crate::packets::ContainerRegistryCleanupPacket<Self>;
    type ContainerSetDataPacket =
        nexus_protocol_v662::packets::ContainerSetDataPacket<Self>;
    type CorrectPlayerMovePredictionPacket =
        nexus_protocol_v671::packets::CorrectPlayerMovePredictionPacket<Self>;
    type CraftingDataPacket = nexus_protocol_v662::packets::CraftingDataPacket<Self>;
    type CreatePhotoPacket = nexus_protocol_v662::packets::CreatePhotoPacket;
    type CreativeContentPacket = nexus_protocol_v662::packets::CreativeContentPacket<Self>;
    type CurrentStructureFeaturePacket =
        nexus_protocol_v712::packets::CurrentStructureFeaturePacket;
    type DeathInfoPacket = nexus_protocol_v662::packets::DeathInfoPacket;
    type DebugDrawerPacket = ();
    type DebugInfoPacket = nexus_protocol_v662::packets::DebugInfoPacket<Self>;
    type DimensionDataPacket = nexus_protocol_v662::packets::DimensionDataPacket<Self>;
    type DisconnectPacket = nexus_protocol_v712::packets::DisconnectPacket<Self>;
    type EditorNetworkPacket = nexus_protocol_v662::packets::EditorNetworkPacket;
    type EduUriResourcePacket = nexus_protocol_v662::packets::EduUriResourcePacket<Self>;
    type EducationSettingsPacket =
        nexus_protocol_v662::packets::EducationSettingsPacket<Self>;
    type EmoteListPacket = nexus_protocol_v662::packets::EmoteListPacket<Self>;
    type EmotePacket = crate::packets::EmotePacket<Self>;
    type FeatureRegistryPacket = nexus_protocol_v662::packets::FeatureRegistryPacket;
    type FilterTextPacket = ();
    type GameRulesChangedPacket =
        nexus_protocol_v662::packets::GameRulesChangedPacket<Self>;
    type GameTestRequestPacket = nexus_protocol_v662::packets::GameTestRequestPacket<Self>;
    type GameTestResultsPacket = nexus_protocol_v662::packets::GameTestResultsPacket;
    type GraphicsParameterOverridePacket = ();
    type GuiDataPickItemPacket = nexus_protocol_v662::packets::GuiDataPickItemPacket;
    type HurtArmorPacket = nexus_protocol_v662::packets::HurtArmorPacket;
    type InteractPacket = nexus_protocol_v662::packets::InteractPacket<Self>;
    type InventoryContentPacket = crate::packets::InventoryContentPacket<Self>;
    type InventorySlotPacket = crate::packets::InventorySlotPacket<Self>;
    type InventoryTransactionPacket =
        nexus_protocol_v662::packets::InventoryTransactionPacket<Self>;
    type ItemComponentPacket = nexus_protocol_v662::packets::ItemComponentPacket;
    type ItemStackRequestPacket =
        nexus_protocol_v662::packets::ItemStackRequestPacket<Self>;
    type ItemStackResponsePacket =
        nexus_protocol_v662::packets::ItemStackResponsePacket<Self>;
    type JigsawStructureDataPacket =
        nexus_protocol_v712::packets::JigsawStructureDataPacket;
    type LabTablePacket = nexus_protocol_v662::packets::LabTablePacket<Self>;
    type LecternUpdatePacket = nexus_protocol_v662::packets::LecternUpdatePacket<Self>;
    type LegacyTelemetryEventPacket =
        nexus_protocol_v685::packets::LegacyTelemetryEventPacket<Self>;
    type LessonProgressPacket = nexus_protocol_v662::packets::LessonProgressPacket<Self>;
    type LevelChunkPacket = nexus_protocol_v662::packets::LevelChunkPacket<Self>;
    type LevelEventGenericPacket =
        nexus_protocol_v662::packets::LevelEventGenericPacket<Self>;
    type LevelEventPacket = nexus_protocol_v662::packets::LevelEventPacket;
    type LevelSoundEventPacket = nexus_protocol_v662::packets::LevelSoundEventPacket<Self>;
    type LevelSoundEventV1Packet =
        nexus_protocol_v662::packets::LevelSoundEventV1Packet<Self>;
    type LevelSoundEventV2Packet =
        nexus_protocol_v662::packets::LevelSoundEventV2Packet<Self>;
    type LocatorBarPacket = ();
    type LoginPacket = nexus_protocol_v662::packets::LoginPacket;
    type MapCreateLockedCopyPacket =
        nexus_protocol_v662::packets::MapCreateLockedCopyPacket<Self>;
    type MapInfoRequestPacket = nexus_protocol_v662::packets::MapInfoRequestPacket<Self>;
    type MobArmorEquipmentPacket =
        nexus_protocol_v712::packets::MobArmorEquipmentPacket<Self>;
    type MobEffectPacket = nexus_protocol_v662::packets::MobEffectPacket<Self>;
    type MobEquipmentPacket = nexus_protocol_v662::packets::MobEquipmentPacket<Self>;
    type ModalFormRequestPacket = nexus_protocol_v662::packets::ModalFormRequestPacket;
    type ModalFormResponsePacket =
        nexus_protocol_v662::packets::ModalFormResponsePacket<Self>;
    type MotionPredictionHintsPacket =
        nexus_protocol_v662::packets::MotionPredictionHintsPacket<Self>;
    type MoveActorAbsolutePacket =
        nexus_protocol_v662::packets::MoveActorAbsolutePacket<Self>;
    type MoveActorDeltaPacket = nexus_protocol_v662::packets::MoveActorDeltaPacket<Self>;
    type MovePlayerPacket = nexus_protocol_v662::packets::MovePlayerPacket<Self>;
    type MovementEffectPacket = ();
    type MovementPredictionSyncPacket = ();
    type MultiplayerSettingsPacket =
        nexus_protocol_v662::packets::MultiplayerSettingsPacket<Self>;
    type NetworkChunkPublisherUpdatePacket =
        nexus_protocol_v662::packets::NetworkChunkPublisherUpdatePacket<Self>;
    type NetworkSettingsPacket = nexus_protocol_v662::packets::NetworkSettingsPacket<Self>;
    type NetworkStackLatencyPacket =
        nexus_protocol_v662::packets::NetworkStackLatencyPacket;
    type NpcDialoguePacket = nexus_protocol_v662::packets::NpcDialoguePacket;
    type NpcRequestPacket = nexus_protocol_v662::packets::NpcRequestPacket<Self>;
    type OnScreenTextureAnimationPacket =
        nexus_protocol_v662::packets::OnScreenTextureAnimationPacket;
    type OpenSignPacket = nexus_protocol_v662::packets::OpenSignPacket<Self>;
    type PacketViolationWarningPacket =
        nexus_protocol_v662::packets::PacketViolationWarningPacket<Self>;
    type PartyChangedPacket = ();
    type PartyDestinationCookieResponsePacket = ();
    type PassengerJumpPacket = nexus_protocol_v662::packets::PassengerJumpPacket;
    type PhotoTransferPacket = nexus_protocol_v662::packets::PhotoTransferPacket<Self>;
    type PlaySoundPacket = nexus_protocol_v662::packets::PlaySoundPacket<Self>;
    type PlayStatusPacket = nexus_protocol_v662::packets::PlayStatusPacket<Self>;
    type PlayerActionPacket = nexus_protocol_v662::packets::PlayerActionPacket<Self>;
    type PlayerArmorDamagePacket = nexus_protocol_v712::packets::PlayerArmorDamagePacket;
    type PlayerAuthInputPacket = nexus_protocol_v662::packets::PlayerAuthInputPacket<Self>;
    type PlayerEnchantOptionsPacket =
        nexus_protocol_v662::packets::PlayerEnchantOptionsPacket<Self>;
    type PlayerFogPacket = nexus_protocol_v662::packets::PlayerFogPacket;
    type PlayerHotbarPacket = nexus_protocol_v662::packets::PlayerHotbarPacket<Self>;
    type PlayerInputPacket = nexus_protocol_v662::packets::PlayerInputPacket;
    type PlayerListPacket = nexus_protocol_v662::packets::PlayerListPacket<Self>;
    type PlayerLocationPacket = ();
    type PlayerSkinPacket = nexus_protocol_v662::packets::PlayerSkinPacket<Self>;
    type PlayerStartItemCooldownPacket =
        nexus_protocol_v662::packets::PlayerStartItemCooldownPacket;
    type PlayerToggleArmorVisibilityRequestPacket = ();
    type PlayerToggleCrafterSlotRequestPacket =
        nexus_protocol_v662::packets::PlayerToggleCrafterSlotRequestPacket;
    type PlayerUpdateEntityOverridesPacket = ();
    type PlayerVideoCapturePacket = ();
    type PositionTrackingDBClientRequestPacket =
        nexus_protocol_v662::packets::PositionTrackingDBClientRequestPacket<Self>;
    type PositionTrackingDBServerBroadcastPacket =
        nexus_protocol_v662::packets::PositionTrackingDBServerBroadcastPacket<Self>;
    type PurchaseReceiptPacket = nexus_protocol_v662::packets::PurchaseReceiptPacket;
    type RecordStartedPacket = ();
    type RefreshEntitlementsPacket =
        nexus_protocol_v662::packets::RefreshEntitlementsPacket;
    type RemoveActorPacket = nexus_protocol_v662::packets::RemoveActorPacket<Self>;
    type RemoveObjectivePacket = nexus_protocol_v662::packets::RemoveObjectivePacket;
    type RemoveVolumeEntityPacket =
        nexus_protocol_v662::packets::RemoveVolumeEntityPacket<Self>;
    type RequestAbilityPacket = nexus_protocol_v662::packets::RequestAbilityPacket<Self>;
    type RequestChunkRadiusPacket = nexus_protocol_v662::packets::RequestChunkRadiusPacket;
    type RequestNetworkSettingsPacket =
        nexus_protocol_v662::packets::RequestNetworkSettingsPacket;
    type RequestPermissionsPacket =
        nexus_protocol_v662::packets::RequestPermissionsPacket<Self>;
    type ResourcePackChunkDataPacket =
        nexus_protocol_v662::packets::ResourcePackChunkDataPacket;
    type ResourcePackChunkRequestPacket =
        nexus_protocol_v662::packets::ResourcePackChunkRequestPacket;
    type ResourcePackClientResponsePacket =
        nexus_protocol_v662::packets::ResourcePackClientResponsePacket<Self>;
    type ResourcePackDataInfoPacket =
        nexus_protocol_v662::packets::ResourcePackDataInfoPacket<Self>;
    type ResourcePackStackPacket =
        nexus_protocol_v671::packets::ResourcePackStackPacket<Self>;
    type ResourcePacksInfoPacket = crate::packets::ResourcePacksInfoPacket;
    type ResourcePacksReadyForValidationPacket = ();
    type RespawnPacket = nexus_protocol_v662::packets::RespawnPacket<Self>;
    type ScriptMessagePacket = nexus_protocol_v662::packets::ScriptMessagePacket;
    type SendPartyDestinationCookiePacket = ();
    type ServerBoundCursorItemDragPacket = ();
    type ServerBoundDataDrivenClosedPacket = ();
    type ServerBoundDataStorePacket = ();
    type ServerBoundDiagnosticsPacket =
        nexus_protocol_v712::packets::ServerBoundDiagnosticsPacket;
    type ServerBoundLoadingScreenPacket =
        nexus_protocol_v712::packets::ServerBoundLoadingScreenPacket;
    type ServerBoundMatchmakingCancelPacket = ();
    type ServerBoundPackSettingChangePacket = ();
    type ServerBoundRegisterAudioContentPacket = ();
    type ServerBoundRequestOnlineMusicPlaybackPacket = ();
    type ServerBoundStonecutterSetRecipePacket = ();
    type ServerPlayerPostMovePositionPacket =
        nexus_protocol_v662::packets::ServerPlayerPostMovePositionPacket;
    type ServerPresenceInfoPacket = ();
    type ServerSettingsRequestPacket =
        nexus_protocol_v662::packets::ServerSettingsRequestPacket;
    type ServerSettingsResponsePacket =
        nexus_protocol_v662::packets::ServerSettingsResponsePacket;
    type ServerStatsPacket = nexus_protocol_v662::packets::ServerStatsPacket;
    type ServerStoreInfoPacket = ();
    type ServerToClientHandshakePacket =
        nexus_protocol_v662::packets::ServerToClientHandshakePacket;
    type SetActorDataPacket = nexus_protocol_v662::packets::SetActorDataPacket<Self>;
    type SetActorLinkPacket = nexus_protocol_v662::packets::SetActorLinkPacket<Self>;
    type SetActorMotionPacket = nexus_protocol_v662::packets::SetActorMotionPacket<Self>;
    type SetCommandsEnabledPacket = nexus_protocol_v662::packets::SetCommandsEnabledPacket;
    type SetDefaultGameTypePacket =
        nexus_protocol_v662::packets::SetDefaultGameTypePacket<Self>;
    type SetDifficultyPacket = nexus_protocol_v662::packets::SetDifficultyPacket;
    type SetDisplayObjectivePacket =
        nexus_protocol_v662::packets::SetDisplayObjectivePacket<Self>;
    type SetHealthPacket = nexus_protocol_v662::packets::SetHealthPacket;
    type SetHudPacket = nexus_protocol_v662::packets::SetHudPacket<Self>;
    type SetLastHurtByPacket = nexus_protocol_v662::packets::SetLastHurtByPacket<Self>;
    type SetLocalPlayerAsInitializedPacket =
        nexus_protocol_v662::packets::SetLocalPlayerAsInitializedPacket<Self>;
    type SetMovementAuthorityPacket = ();
    type SetPassengerOfBlockPacket = ();
    type SetPlayerFurnaceOptionsPacket = ();
    type SetPlayerGameTypePacket =
        nexus_protocol_v662::packets::SetPlayerGameTypePacket<Self>;
    type SetPlayerInventoryOptionsPacket =
        nexus_protocol_v662::packets::SetPlayerInventoryOptionsPacket<Self>;
    type SetScorePacket = nexus_protocol_v662::packets::SetScorePacket<Self>;
    type SetScoreboardIdentityPacket =
        nexus_protocol_v662::packets::SetScoreboardIdentityPacket<Self>;
    type SetSpawnPositionPacket =
        nexus_protocol_v662::packets::SetSpawnPositionPacket<Self>;
    type SetTimePacket = nexus_protocol_v662::packets::SetTimePacket;
    type SetTitlePacket = nexus_protocol_v712::packets::SetTitlePacket;
    type SettingsCommandPacket = nexus_protocol_v662::packets::SettingsCommandPacket;
    type ShowCreditsPacket = nexus_protocol_v662::packets::ShowCreditsPacket<Self>;
    type ShowProfilePacket = nexus_protocol_v662::packets::ShowProfilePacket;
    type ShowStoreOfferPacket = nexus_protocol_v662::packets::ShowStoreOfferPacket<Self>;
    type SimpleEventPacket = nexus_protocol_v662::packets::SimpleEventPacket;
    type SimulationTypePacket = nexus_protocol_v662::packets::SimulationTypePacket<Self>;
    type SpawnExperienceOrbPacket = nexus_protocol_v662::packets::SpawnExperienceOrbPacket;
    type SpawnParticleEffectPacket =
        nexus_protocol_v662::packets::SpawnParticleEffectPacket<Self>;
    type StartGamePacket = nexus_protocol_v662::packets::StartGamePacket<Self>;
    type StopSoundPacket = nexus_protocol_v712::packets::StopSoundPacket;
    type StructureBlockUpdatePacket =
        nexus_protocol_v662::packets::StructureBlockUpdatePacket<Self>;
    type StructureDataRequestPacket =
        nexus_protocol_v662::packets::StructureDataRequestPacket<Self>;
    type StructureDataResponsePacket =
        nexus_protocol_v662::packets::StructureDataResponsePacket<Self>;
    type SubChunkPacket = nexus_protocol_v662::packets::SubChunkPacket<Self>;
    type SubChunkRequestPacket = nexus_protocol_v662::packets::SubChunkRequestPacket<Self>;
    type SubClientLoginPacket = nexus_protocol_v662::packets::SubClientLoginPacket;
    type SyncActorPropertyPacket = nexus_protocol_v662::packets::SyncActorPropertyPacket;
    type SyncWorldClocksPacket = ();
    type TakeItemActorPacket = nexus_protocol_v662::packets::TakeItemActorPacket<Self>;
    type TextPacket = nexus_protocol_v685::packets::TextPacket<Self>;
    type TickSyncPacket = ();
    type TickingAreaLoadStatusPacket =
        nexus_protocol_v662::packets::TickingAreaLoadStatusPacket;
    type ToastRequestPacket = nexus_protocol_v662::packets::ToastRequestPacket;
    type TransferPlayerPacket = crate::packets::TransferPlayerPacket;
    type TrimDataPacket = nexus_protocol_v662::packets::TrimDataPacket;
    type UnlockedRecipesPacket = nexus_protocol_v662::packets::UnlockedRecipesPacket;
    type UpdateAbilitiesPacket = nexus_protocol_v662::packets::UpdateAbilitiesPacket<Self>;
    type UpdateAdventureSettingsPacket =
        nexus_protocol_v662::packets::UpdateAdventureSettingsPacket<Self>;
    type UpdateAttributesPacket = crate::packets::UpdateAttributesPacket<Self>;
    type UpdateBlockPacket = nexus_protocol_v662::packets::UpdateBlockPacket<Self>;
    type UpdateBlockSyncedPacket =
        nexus_protocol_v662::packets::UpdateBlockSyncedPacket<Self>;
    type UpdateClientInputLocksPacket =
        nexus_protocol_v662::packets::UpdateClientInputLocksPacket;
    type UpdateClientOptionsPacket = ();
    type UpdateEquipPacket = nexus_protocol_v662::packets::UpdateEquipPacket<Self>;
    type UpdatePlayerGameTypePacket =
        nexus_protocol_v671::packets::UpdatePlayerGameTypePacket<Self>;
    type UpdateSoftEnumPacket = nexus_protocol_v662::packets::UpdateSoftEnumPacket<Self>;
    type UpdateSubChunkBlocksPacket =
        nexus_protocol_v662::packets::UpdateSubChunkBlocksPacket<Self>;
    type UpdateTradePacket = nexus_protocol_v662::packets::UpdateTradePacket<Self>;
    type VirtualContainerClosePacket = ();
    type VirtualContainerOpenPacket = ();
    type VoxelShapesPacket = ();
}
impl ProtoVersionTypes for V729 {
    type ActorLink = nexus_protocol_v712::types::ActorLink<Self>;
    type ActorRuntimeID = nexus_protocol_v662::types::ActorRuntimeID;
    type ActorUniqueID = nexus_protocol_v662::types::ActorUniqueID;
    type AdventureSettings = nexus_protocol_v662::types::AdventureSettings;
    type BaseDescription = nexus_protocol_v662::types::BaseDescription<Self>;
    type BaseGameVersion = nexus_protocol_v662::types::BaseGameVersion;
    type BiomeCappedSurfaceData = ();
    type BiomeClimateData = ();
    type BiomeConditionalTransformationData = ();
    type BiomeConsolidatedFeatureList = ();
    type BiomeCoordinateData = ();
    type BiomeDefinition = ();
    type BiomeDefinitionChunkGenData = ();
    type BiomeElementData = ();
    type BiomeLegacyWorldGenRulesData = ();
    type BiomeMesaSurfaceData = ();
    type BiomeMountainParamsData = ();
    type BiomeMultinoiseGenRulesData = ();
    type BiomeNoiseGradientSurfaceData = ();
    type BiomeOverworldGenRulesData = ();
    type BiomeReplacementData = ();
    type BiomeScatterParamData = ();
    type BiomeSurfaceBuilderData = ();
    type BiomeSurfaceMaterialAdjustmentData = ();
    type BiomeSurfaceMaterialData = ();
    type BiomeWeightedData = ();
    type BiomeWeightedTemperatureData = ();
    type BlockPos = nexus_protocol_v662::types::BlockPos;
    type CameraAimAssistCategories = ();
    type CameraAimAssistCategory = ();
    type CameraAimAssistItemSettings = ();
    type CameraAimAssistPreset = ();
    type CameraAimAssistPresetDefinition = ();
    type CameraAimAssistPriority = ();
    type CameraPreset = crate::types::CameraPreset;
    type CameraPresets = nexus_protocol_v662::types::CameraPresets<Self>;
    type CameraSplineInstruction = ();
    type ChunkPos = nexus_protocol_v662::types::ChunkPos;
    type Color = ();
    type CommandOriginData = nexus_protocol_v662::types::CommandOriginData<Self>;
    type ContainerMixDataEntry = nexus_protocol_v662::types::ContainerMixDataEntry;
    type CraftingDataEntry = nexus_protocol_v662::types::CraftingDataEntry<Self>;
    type CraftingRecipeIngredient = ();
    type DataItem = nexus_protocol_v662::types::DataItem<Self>;
    type DebugShape = ();
    type DimensionDefinitionGroup = nexus_protocol_v662::types::DimensionDefinitionGroup;
    type EduSharedUriResource = nexus_protocol_v662::types::EduSharedUriResource;
    type EducationLevelSettings = nexus_protocol_v662::types::EducationLevelSettings;
    type EntityNetID = nexus_protocol_v662::types::EntityNetID;
    type Experiments = nexus_protocol_v662::types::Experiments;
    type FullContainerName = crate::types::FullContainerName<Self>;
    type GameRulesChangedPacketData =
        nexus_protocol_v662::types::GameRulesChangedPacketData;
    type GatheringsConfig = ();
    type InventoryAction = nexus_protocol_v662::types::InventoryAction<Self>;
    type InventorySource = nexus_protocol_v662::types::InventorySource<Self>;
    type InventoryTransaction = nexus_protocol_v662::types::InventoryTransaction<Self>;
    type ItemData = nexus_protocol_v662::types::ItemData;
    type ItemEnchants = nexus_protocol_v662::types::ItemEnchants<Self>;
    type ItemReleaseTransactionData =
        nexus_protocol_v662::types::ItemReleaseTransactionData<Self>;
    type ItemStackRequestNetworkItemInstanceDescriptor = ();
    type ItemStackRequestSlotInfo =
        nexus_protocol_v712::types::ItemStackRequestSlotInfo<Self>;
    type ItemStackResponseContainerInfo =
        nexus_protocol_v712::types::ItemStackResponseContainerInfo<Self>;
    type ItemStackResponseInfo = nexus_protocol_v662::types::ItemStackResponseInfo<Self>;
    type ItemStackResponseSlotInfo = nexus_protocol_v662::types::ItemStackResponseSlotInfo;
    type ItemUseOnEntityTransactionData =
        nexus_protocol_v662::types::ItemUseOnEntityTransactionData<Self>;
    type ItemUseTransactionData = nexus_protocol_v712::types::ItemUseTransactionData<Self>;
    type LevelSettings = nexus_protocol_v685::types::LevelSettings<Self>;
    type MapDecoration = nexus_protocol_v662::types::MapDecoration;
    type MapItemTrackedActorUniqueID =
        nexus_protocol_v662::types::MapItemTrackedActorUniqueID<Self>;
    type MaterialReducerDataEntry = nexus_protocol_v662::types::MaterialReducerDataEntry;
    type MolangVariableMap = nexus_protocol_v662::types::MolangVariableMap;
    type MoveActorAbsoluteData = nexus_protocol_v662::types::MoveActorAbsoluteData<Self>;
    type MoveActorDeltaData = nexus_protocol_v662::types::MoveActorDeltaData<Self>;
    type MovePlayerTeleportData = ();
    type MultiRecipe = ();
    type NetworkBlockPosition = nexus_protocol_v662::types::NetworkBlockPosition;
    type NetworkItemInstanceDescriptor =
        nexus_protocol_v662::types::NetworkItemInstanceDescriptor;
    type NetworkItemStackDescriptor =
        nexus_protocol_v662::types::NetworkItemStackDescriptor;
    type NetworkItemStackDescriptorV2 = ();
    type NetworkPermissions = nexus_protocol_v662::types::NetworkPermissions;
    type PackedItemUseLegacyInventoryTransaction =
        nexus_protocol_v712::types::PackedItemUseLegacyInventoryTransaction<Self>;
    type PassengerOfBlockArguments = ();
    type PlayerBlockActionData = nexus_protocol_v662::types::PlayerBlockActionData<Self>;
    type PositionTrackingId = nexus_protocol_v662::types::PositionTrackingId;
    type PotionMixDataEntry = nexus_protocol_v662::types::PotionMixDataEntry;
    type PropertySyncData = nexus_protocol_v662::types::PropertySyncData;
    type RecipeIngredient = nexus_protocol_v662::types::RecipeIngredient<Self>;
    type RecipeUnlockingRequirement =
        nexus_protocol_v685::types::RecipeUnlockingRequirement<Self>;
    type RedactableString = ();
    type ScoreboardId = nexus_protocol_v662::types::ScoreboardId;
    type SerializedAbilitiesData =
        nexus_protocol_v662::types::SerializedAbilitiesData<Self>;
    type SerializedSkin = nexus_protocol_v662::types::SerializedSkin<Self>;
    type ShapedRecipe = nexus_protocol_v685::types::ShapedRecipe<Self>;
    type ShapelessRecipe = nexus_protocol_v685::types::ShapelessRecipe<Self>;
    type ShulkerBoxRecipe = nexus_protocol_v662::types::ShulkerBoxRecipe<Self>;
    type SignedAudioContent = ();
    type SmithingTransformRecipe =
        nexus_protocol_v662::types::SmithingTransformRecipe<Self>;
    type SmithingTrimRecipe = nexus_protocol_v662::types::SmithingTrimRecipe<Self>;
    type SoundData = ();
    type SpawnSettings = nexus_protocol_v662::types::SpawnSettings<Self>;
    type StructureEditorData = nexus_protocol_v662::types::StructureEditorData<Self>;
    type StructureSettings = nexus_protocol_v662::types::StructureSettings<Self>;
    type SubChunkPos = nexus_protocol_v662::types::SubChunkPos;
    type SubChunkPosOffset = nexus_protocol_v662::types::SubChunkPosOffset;
    type SyncedPlayerMovementSettings =
        nexus_protocol_v662::types::SyncedPlayerMovementSettings<Self>;
    type WebSocketPacketData = nexus_protocol_v662::types::WebSocketPacketData;
}
impl ProtoVersionEnums for V729 {
    type AbilitiesIndex = nexus_protocol_v662::enums::AbilitiesIndex;
    type ActorBlockSyncMessageID = nexus_protocol_v662::enums::ActorBlockSyncMessageID;
    type ActorDamageCause = nexus_protocol_v662::enums::ActorDamageCause;
    type ActorDataIDs = nexus_protocol_v685::enums::ActorDataIDs;
    type ActorEvent = nexus_protocol_v662::enums::ActorEvent;
    type ActorFlags = nexus_protocol_v671::enums::ActorFlags;
    type ActorLinkType = nexus_protocol_v662::enums::ActorLinkType;
    type ActorType = nexus_protocol_v662::enums::ActorType;
    type AgentActionType = nexus_protocol_v662::enums::AgentActionType;
    type AimAssistAction = crate::enums::AimAssistAction;
    type AnimatedTextureType = nexus_protocol_v662::enums::AnimatedTextureType;
    type AnimationExpression = nexus_protocol_v662::enums::AnimationExpression;
    type AnimationMode = nexus_protocol_v662::enums::AnimationMode;
    type ArmSizeType = ();
    type AttributeModifierOperation =
        nexus_protocol_v662::enums::AttributeModifierOperation;
    type AttributeOperands = nexus_protocol_v662::enums::AttributeOperands;
    type AuthoritativeMovementMode = ();
    type BookEditAction = nexus_protocol_v662::enums::BookEditAction;
    type BossEventUpdateType = nexus_protocol_v662::enums::BossEventUpdateType<Self>;
    type BuildPlatform = nexus_protocol_v662::enums::BuildPlatform;
    type CameraAimAssistOperation = ();
    type CameraShakeAction = nexus_protocol_v662::enums::CameraShakeAction;
    type CameraShakeType = nexus_protocol_v662::enums::CameraShakeType;
    type CameraSplineEaseType = ();
    type CameraSplineType = ();
    type ChatRestrictionLevel = nexus_protocol_v662::enums::ChatRestrictionLevel;
    type CodeBuilderCodeStatus = nexus_protocol_v685::enums::CodeBuilderCodeStatus;
    type CodeBuilderStorageCategory =
        nexus_protocol_v662::enums::CodeBuilderStorageCategory;
    type CodeBuilderStorageOperation =
        nexus_protocol_v662::enums::CodeBuilderStorageOperation;
    type CommandBlockMode = nexus_protocol_v662::enums::CommandBlockMode;
    type CommandOriginType = nexus_protocol_v662::enums::CommandOriginType;
    type CommandOutputType = nexus_protocol_v662::enums::CommandOutputType;
    type CommandParameterOption = nexus_protocol_v662::enums::CommandParameterOption;
    type CommandPermissionLevel = nexus_protocol_v662::enums::CommandPermissionLevel;
    type ComplexInventoryTransactionType =
        nexus_protocol_v662::enums::ComplexInventoryTransactionType;
    type ConnectionFailReason = nexus_protocol_v662::enums::ConnectionFailReason;
    type ContainerEnumName = nexus_protocol_v712::enums::ContainerEnumName;
    type ContainerID = nexus_protocol_v662::enums::ContainerID;
    type ContainerType = nexus_protocol_v662::enums::ContainerType;
    type ControlScheme = ();
    type CraftingDataEntryType = nexus_protocol_v662::enums::CraftingDataEntryType<Self>;
    type DataItemType = nexus_protocol_v662::enums::DataItemType<Self>;
    type Difficulty = nexus_protocol_v662::enums::Difficulty;
    type EasingType = nexus_protocol_v662::enums::EasingType;
    type EditorWorldType = nexus_protocol_v662::enums::EditorWorldType;
    type EducationEditionOffer = nexus_protocol_v662::enums::EducationEditionOffer;
    type EnchantType = nexus_protocol_v662::enums::EnchantType;
    type GamePublishSetting = nexus_protocol_v662::enums::GamePublishSetting;
    type GameType = nexus_protocol_v662::enums::GameType;
    type GeneratorType = nexus_protocol_v662::enums::GeneratorType;
    type HudElement = nexus_protocol_v662::enums::HudElement;
    type HudVisibility = nexus_protocol_v662::enums::HudVisibility;
    type IdentityDefinitionType = nexus_protocol_v662::enums::IdentityDefinitionType<Self>;
    type InputMode = nexus_protocol_v662::enums::InputMode;
    type InteractionType = nexus_protocol_v662::enums::InteractionType;
    type InventoryLayout = nexus_protocol_v662::enums::InventoryLayout;
    type InventoryLeftTabIndex = nexus_protocol_v662::enums::InventoryLeftTabIndex;
    type InventoryRightTabIndex = nexus_protocol_v662::enums::InventoryRightTabIndex;
    type InventorySourceFlags = nexus_protocol_v662::enums::InventorySourceFlags;
    type InventorySourceType = nexus_protocol_v662::enums::InventorySourceType;
    type ItemDescriptorType = nexus_protocol_v662::enums::ItemDescriptorType;
    type ItemReleaseInventoryTransactionType =
        nexus_protocol_v662::enums::ItemReleaseInventoryTransactionType;
    type ItemStackNetResult = nexus_protocol_v662::enums::ItemStackNetResult<Self>;
    type ItemStackRequestActionType =
        nexus_protocol_v712::enums::ItemStackRequestActionType<Self>;
    type ItemUseInventoryTransactionType =
        nexus_protocol_v662::enums::ItemUseInventoryTransactionType;
    type ItemUseMethod = nexus_protocol_v662::enums::ItemUseMethod;
    type ItemUseOnActorInventoryTransactionType =
        nexus_protocol_v662::enums::ItemUseOnActorInventoryTransactionType;
    type ItemVersion = ();
    type LabTableReactionType = nexus_protocol_v662::enums::LabTableReactionType;
    type LessonAction = nexus_protocol_v662::enums::LessonAction;
    type LevelEvent = nexus_protocol_v685::enums::LevelEvent;
    type LevelSoundEventType = crate::enums::LevelSoundEventType;
    type MinecraftPacketIds = nexus_protocol_v662::enums::MinecraftPacketIds;
    type Mirror = nexus_protocol_v662::enums::Mirror;
    type ModalFormCancelReason = nexus_protocol_v662::enums::ModalFormCancelReason;
    type MolangVersion = nexus_protocol_v662::enums::MolangVersion;
    type MovementEffectType = ();
    type MultiplayerSettingsPacketType =
        nexus_protocol_v662::enums::MultiplayerSettingsPacketType;
    type NewInteractionModel = nexus_protocol_v662::enums::NewInteractionModel;
    type ObjectiveSortOrder = nexus_protocol_v662::enums::ObjectiveSortOrder;
    type POIBlockInteractionType = nexus_protocol_v662::enums::POIBlockInteractionType;
    type PackType = nexus_protocol_v662::enums::PackType;
    type PacketCompressionAlgorithm =
        nexus_protocol_v662::enums::PacketCompressionAlgorithm;
    type PacketViolationSeverity = nexus_protocol_v662::enums::PacketViolationSeverity;
    type PacketViolationType = nexus_protocol_v662::enums::PacketViolationType;
    type ParticleType = nexus_protocol_v685::enums::ParticleType;
    type PersonaPieceType = ();
    type PhotoType = nexus_protocol_v662::enums::PhotoType;
    type PlayStatus = nexus_protocol_v662::enums::PlayStatus;
    type PlayerAuthInputData = ();
    type PlayerPermissionLevel = nexus_protocol_v662::enums::PlayerPermissionLevel;
    type PlayerPositionMode = nexus_protocol_v662::enums::PlayerPositionMode;
    type PlayerRespawnState = nexus_protocol_v662::enums::PlayerRespawnState;
    type PredictionType = nexus_protocol_v712::enums::PredictionType;
    type ResourcePackResponse = nexus_protocol_v662::enums::ResourcePackResponse;
    type Rotation = nexus_protocol_v662::enums::Rotation;
    type ServerAuthMovementMode = nexus_protocol_v662::enums::ServerAuthMovementMode;
    type ShowStoreOfferRedirectType =
        nexus_protocol_v662::enums::ShowStoreOfferRedirectType;
    type SimulationType = nexus_protocol_v662::enums::SimulationType;
    type SoftEnumUpdateType = nexus_protocol_v662::enums::SoftEnumUpdateType;
    type SpawnBiomeType = nexus_protocol_v662::enums::SpawnBiomeType;
    type SpawnPositionType = nexus_protocol_v662::enums::SpawnPositionType;
    type StructureBlockType = nexus_protocol_v662::enums::StructureBlockType;
    type StructureRedstoneSaveMode = nexus_protocol_v662::enums::StructureRedstoneSaveMode;
    type StructureTemplateRequestOperation =
        nexus_protocol_v662::enums::StructureTemplateRequestOperation;
    type StructureTemplateResponseType =
        nexus_protocol_v662::enums::StructureTemplateResponseType;
    type TeleportationCause = nexus_protocol_v662::enums::TeleportationCause;
    type TextPacketType = nexus_protocol_v662::enums::TextPacketType;
    type TextProcessingEventOrigin = nexus_protocol_v662::enums::TextProcessingEventOrigin;
    type UIProfile = nexus_protocol_v662::enums::UIProfile;
}
impl ProtoVersion for V729 {
    const PROTOCOL_VERSION: u32 = 729u32;
    const PROTOCOL_BRANCH: &str = "r/21_u3";
    const GAME_VERSION: &str = "1.21.30";
    const RAKNET_VERSION: u8 = 11u8;
}
#[cfg(feature = "packet-dyn")]
impl AsRef<dyn nexus_protocol_codec::PacketDyn> for V729 {
    fn as_ref(&self) -> &dyn nexus_protocol_codec::PacketDyn {
        match self {
            V729::ActorEventPacket(pk) => pk.as_ref(),
            V729::ActorPickRequestPacket(pk) => pk.as_ref(),
            V729::AddActorPacket(pk) => pk.as_ref(),
            V729::AddBehaviourTreePacket(pk) => pk.as_ref(),
            V729::AddItemActorPacket(pk) => pk.as_ref(),
            V729::AddPaintingPacket(pk) => pk.as_ref(),
            V729::AddPlayerPacket(pk) => pk.as_ref(),
            V729::AddVolumeEntityPacket(pk) => pk.as_ref(),
            V729::AgentActionEventPacket(pk) => pk.as_ref(),
            V729::AgentAnimationPacket(pk) => pk.as_ref(),
            V729::AnimateEntityPacket(pk) => pk.as_ref(),
            V729::AnimatePacket(pk) => pk.as_ref(),
            V729::AnvilDamagePacket(pk) => pk.as_ref(),
            V729::AutomationClientConnectPacket(pk) => pk.as_ref(),
            V729::AvailableActorIdentifiersPacket(pk) => pk.as_ref(),
            V729::AvailableCommandsPacket(pk) => pk.as_ref(),
            V729::AwardAchievementPacket(pk) => pk.as_ref(),
            V729::BiomeDefinitionListPacket(pk) => pk.as_ref(),
            V729::BlockActorDataPacket(pk) => pk.as_ref(),
            V729::BlockEventPacket(pk) => pk.as_ref(),
            V729::BlockPickRequestPacket(pk) => pk.as_ref(),
            V729::BookEditPacket(pk) => pk.as_ref(),
            V729::BossEventPacket(pk) => pk.as_ref(),
            V729::CameraAimAssistPacket(pk) => pk.as_ref(),
            V729::CameraInstructionPacket(pk) => pk.as_ref(),
            V729::CameraPacket(pk) => pk.as_ref(),
            V729::CameraPresetsPacket(pk) => pk.as_ref(),
            V729::CameraShakePacket(pk) => pk.as_ref(),
            V729::ChangeDimensionPacket(pk) => pk.as_ref(),
            V729::ChangeMobPropertyPacket(pk) => pk.as_ref(),
            V729::ChunkRadiusUpdatedPacket(pk) => pk.as_ref(),
            V729::ClientBoundCloseFormPacket(pk) => pk.as_ref(),
            V729::ClientBoundDebugRendererPacket(pk) => pk.as_ref(),
            V729::ClientBoundMapItemDataPacket(pk) => pk.as_ref(),
            V729::ClientCacheBlobStatusPacket(pk) => pk.as_ref(),
            V729::ClientCacheMissResponsePacket(pk) => pk.as_ref(),
            V729::ClientCacheStatusPacket(pk) => pk.as_ref(),
            V729::ClientToServerHandshakePacket(pk) => pk.as_ref(),
            V729::CodeBuilderPacket(pk) => pk.as_ref(),
            V729::CodeBuilderSourcePacket(pk) => pk.as_ref(),
            V729::CommandBlockUpdatePacket(pk) => pk.as_ref(),
            V729::CommandOutputPacket(pk) => pk.as_ref(),
            V729::CommandRequestPacket(pk) => pk.as_ref(),
            V729::CompletedUsingItemPacket(pk) => pk.as_ref(),
            V729::CompressedBiomeDefinitionListPacket(pk) => pk.as_ref(),
            V729::ContainerClosePacket(pk) => pk.as_ref(),
            V729::ContainerOpenPacket(pk) => pk.as_ref(),
            V729::ContainerRegistryCleanupPacket(pk) => pk.as_ref(),
            V729::ContainerSetDataPacket(pk) => pk.as_ref(),
            V729::CorrectPlayerMovePredictionPacket(pk) => pk.as_ref(),
            V729::CraftingDataPacket(pk) => pk.as_ref(),
            V729::CreatePhotoPacket(pk) => pk.as_ref(),
            V729::CreativeContentPacket(pk) => pk.as_ref(),
            V729::CurrentStructureFeaturePacket(pk) => pk.as_ref(),
            V729::DeathInfoPacket(pk) => pk.as_ref(),
            V729::DebugInfoPacket(pk) => pk.as_ref(),
            V729::DimensionDataPacket(pk) => pk.as_ref(),
            V729::DisconnectPacket(pk) => pk.as_ref(),
            V729::EditorNetworkPacket(pk) => pk.as_ref(),
            V729::EduUriResourcePacket(pk) => pk.as_ref(),
            V729::EducationSettingsPacket(pk) => pk.as_ref(),
            V729::EmoteListPacket(pk) => pk.as_ref(),
            V729::EmotePacket(pk) => pk.as_ref(),
            V729::FeatureRegistryPacket(pk) => pk.as_ref(),
            V729::GameRulesChangedPacket(pk) => pk.as_ref(),
            V729::GameTestRequestPacket(pk) => pk.as_ref(),
            V729::GameTestResultsPacket(pk) => pk.as_ref(),
            V729::GuiDataPickItemPacket(pk) => pk.as_ref(),
            V729::HurtArmorPacket(pk) => pk.as_ref(),
            V729::InteractPacket(pk) => pk.as_ref(),
            V729::InventoryContentPacket(pk) => pk.as_ref(),
            V729::InventorySlotPacket(pk) => pk.as_ref(),
            V729::InventoryTransactionPacket(pk) => pk.as_ref(),
            V729::ItemComponentPacket(pk) => pk.as_ref(),
            V729::ItemStackRequestPacket(pk) => pk.as_ref(),
            V729::ItemStackResponsePacket(pk) => pk.as_ref(),
            V729::JigsawStructureDataPacket(pk) => pk.as_ref(),
            V729::LabTablePacket(pk) => pk.as_ref(),
            V729::LecternUpdatePacket(pk) => pk.as_ref(),
            V729::LegacyTelemetryEventPacket(pk) => pk.as_ref(),
            V729::LessonProgressPacket(pk) => pk.as_ref(),
            V729::LevelChunkPacket(pk) => pk.as_ref(),
            V729::LevelEventGenericPacket(pk) => pk.as_ref(),
            V729::LevelEventPacket(pk) => pk.as_ref(),
            V729::LevelSoundEventPacket(pk) => pk.as_ref(),
            V729::LevelSoundEventV1Packet(pk) => pk.as_ref(),
            V729::LevelSoundEventV2Packet(pk) => pk.as_ref(),
            V729::LoginPacket(pk) => pk.as_ref(),
            V729::MapCreateLockedCopyPacket(pk) => pk.as_ref(),
            V729::MapInfoRequestPacket(pk) => pk.as_ref(),
            V729::MobArmorEquipmentPacket(pk) => pk.as_ref(),
            V729::MobEffectPacket(pk) => pk.as_ref(),
            V729::MobEquipmentPacket(pk) => pk.as_ref(),
            V729::ModalFormRequestPacket(pk) => pk.as_ref(),
            V729::ModalFormResponsePacket(pk) => pk.as_ref(),
            V729::MotionPredictionHintsPacket(pk) => pk.as_ref(),
            V729::MoveActorAbsolutePacket(pk) => pk.as_ref(),
            V729::MoveActorDeltaPacket(pk) => pk.as_ref(),
            V729::MovePlayerPacket(pk) => pk.as_ref(),
            V729::MultiplayerSettingsPacket(pk) => pk.as_ref(),
            V729::NetworkChunkPublisherUpdatePacket(pk) => pk.as_ref(),
            V729::NetworkSettingsPacket(pk) => pk.as_ref(),
            V729::NetworkStackLatencyPacket(pk) => pk.as_ref(),
            V729::NpcDialoguePacket(pk) => pk.as_ref(),
            V729::NpcRequestPacket(pk) => pk.as_ref(),
            V729::OnScreenTextureAnimationPacket(pk) => pk.as_ref(),
            V729::OpenSignPacket(pk) => pk.as_ref(),
            V729::PacketViolationWarningPacket(pk) => pk.as_ref(),
            V729::PassengerJumpPacket(pk) => pk.as_ref(),
            V729::PhotoTransferPacket(pk) => pk.as_ref(),
            V729::PlaySoundPacket(pk) => pk.as_ref(),
            V729::PlayStatusPacket(pk) => pk.as_ref(),
            V729::PlayerActionPacket(pk) => pk.as_ref(),
            V729::PlayerArmorDamagePacket(pk) => pk.as_ref(),
            V729::PlayerAuthInputPacket(pk) => pk.as_ref(),
            V729::PlayerEnchantOptionsPacket(pk) => pk.as_ref(),
            V729::PlayerFogPacket(pk) => pk.as_ref(),
            V729::PlayerHotbarPacket(pk) => pk.as_ref(),
            V729::PlayerInputPacket(pk) => pk.as_ref(),
            V729::PlayerListPacket(pk) => pk.as_ref(),
            V729::PlayerSkinPacket(pk) => pk.as_ref(),
            V729::PlayerStartItemCooldownPacket(pk) => pk.as_ref(),
            V729::PlayerToggleCrafterSlotRequestPacket(pk) => pk.as_ref(),
            V729::PositionTrackingDBClientRequestPacket(pk) => pk.as_ref(),
            V729::PositionTrackingDBServerBroadcastPacket(pk) => pk.as_ref(),
            V729::PurchaseReceiptPacket(pk) => pk.as_ref(),
            V729::RefreshEntitlementsPacket(pk) => pk.as_ref(),
            V729::RemoveActorPacket(pk) => pk.as_ref(),
            V729::RemoveObjectivePacket(pk) => pk.as_ref(),
            V729::RemoveVolumeEntityPacket(pk) => pk.as_ref(),
            V729::RequestAbilityPacket(pk) => pk.as_ref(),
            V729::RequestChunkRadiusPacket(pk) => pk.as_ref(),
            V729::RequestNetworkSettingsPacket(pk) => pk.as_ref(),
            V729::RequestPermissionsPacket(pk) => pk.as_ref(),
            V729::ResourcePackChunkDataPacket(pk) => pk.as_ref(),
            V729::ResourcePackChunkRequestPacket(pk) => pk.as_ref(),
            V729::ResourcePackClientResponsePacket(pk) => pk.as_ref(),
            V729::ResourcePackDataInfoPacket(pk) => pk.as_ref(),
            V729::ResourcePackStackPacket(pk) => pk.as_ref(),
            V729::ResourcePacksInfoPacket(pk) => pk.as_ref(),
            V729::RespawnPacket(pk) => pk.as_ref(),
            V729::ScriptMessagePacket(pk) => pk.as_ref(),
            V729::ServerBoundDiagnosticsPacket(pk) => pk.as_ref(),
            V729::ServerBoundLoadingScreenPacket(pk) => pk.as_ref(),
            V729::ServerPlayerPostMovePositionPacket(pk) => pk.as_ref(),
            V729::ServerSettingsRequestPacket(pk) => pk.as_ref(),
            V729::ServerSettingsResponsePacket(pk) => pk.as_ref(),
            V729::ServerStatsPacket(pk) => pk.as_ref(),
            V729::ServerToClientHandshakePacket(pk) => pk.as_ref(),
            V729::SetActorDataPacket(pk) => pk.as_ref(),
            V729::SetActorLinkPacket(pk) => pk.as_ref(),
            V729::SetActorMotionPacket(pk) => pk.as_ref(),
            V729::SetCommandsEnabledPacket(pk) => pk.as_ref(),
            V729::SetDefaultGameTypePacket(pk) => pk.as_ref(),
            V729::SetDifficultyPacket(pk) => pk.as_ref(),
            V729::SetDisplayObjectivePacket(pk) => pk.as_ref(),
            V729::SetHealthPacket(pk) => pk.as_ref(),
            V729::SetHudPacket(pk) => pk.as_ref(),
            V729::SetLastHurtByPacket(pk) => pk.as_ref(),
            V729::SetLocalPlayerAsInitializedPacket(pk) => pk.as_ref(),
            V729::SetPlayerGameTypePacket(pk) => pk.as_ref(),
            V729::SetPlayerInventoryOptionsPacket(pk) => pk.as_ref(),
            V729::SetScorePacket(pk) => pk.as_ref(),
            V729::SetScoreboardIdentityPacket(pk) => pk.as_ref(),
            V729::SetSpawnPositionPacket(pk) => pk.as_ref(),
            V729::SetTimePacket(pk) => pk.as_ref(),
            V729::SetTitlePacket(pk) => pk.as_ref(),
            V729::SettingsCommandPacket(pk) => pk.as_ref(),
            V729::ShowCreditsPacket(pk) => pk.as_ref(),
            V729::ShowProfilePacket(pk) => pk.as_ref(),
            V729::ShowStoreOfferPacket(pk) => pk.as_ref(),
            V729::SimpleEventPacket(pk) => pk.as_ref(),
            V729::SimulationTypePacket(pk) => pk.as_ref(),
            V729::SpawnExperienceOrbPacket(pk) => pk.as_ref(),
            V729::SpawnParticleEffectPacket(pk) => pk.as_ref(),
            V729::StartGamePacket(pk) => pk.as_ref(),
            V729::StopSoundPacket(pk) => pk.as_ref(),
            V729::StructureBlockUpdatePacket(pk) => pk.as_ref(),
            V729::StructureDataRequestPacket(pk) => pk.as_ref(),
            V729::StructureDataResponsePacket(pk) => pk.as_ref(),
            V729::SubChunkPacket(pk) => pk.as_ref(),
            V729::SubChunkRequestPacket(pk) => pk.as_ref(),
            V729::SubClientLoginPacket(pk) => pk.as_ref(),
            V729::SyncActorPropertyPacket(pk) => pk.as_ref(),
            V729::TakeItemActorPacket(pk) => pk.as_ref(),
            V729::TextPacket(pk) => pk.as_ref(),
            V729::TickingAreaLoadStatusPacket(pk) => pk.as_ref(),
            V729::ToastRequestPacket(pk) => pk.as_ref(),
            V729::TransferPlayerPacket(pk) => pk.as_ref(),
            V729::TrimDataPacket(pk) => pk.as_ref(),
            V729::UnlockedRecipesPacket(pk) => pk.as_ref(),
            V729::UpdateAbilitiesPacket(pk) => pk.as_ref(),
            V729::UpdateAdventureSettingsPacket(pk) => pk.as_ref(),
            V729::UpdateAttributesPacket(pk) => pk.as_ref(),
            V729::UpdateBlockPacket(pk) => pk.as_ref(),
            V729::UpdateBlockSyncedPacket(pk) => pk.as_ref(),
            V729::UpdateClientInputLocksPacket(pk) => pk.as_ref(),
            V729::UpdateEquipPacket(pk) => pk.as_ref(),
            V729::UpdatePlayerGameTypePacket(pk) => pk.as_ref(),
            V729::UpdateSoftEnumPacket(pk) => pk.as_ref(),
            V729::UpdateSubChunkBlocksPacket(pk) => pk.as_ref(),
            V729::UpdateTradePacket(pk) => pk.as_ref(),
            V729::Unknown(pk) => pk.as_ref(),
        }
    }
}
#[cfg(feature = "packet-dyn")]
impl From<V729> for Box<dyn nexus_protocol_codec::PacketDyn> {
    fn from(val: V729) -> Box<dyn nexus_protocol_codec::PacketDyn> {
        match val {
            V729::ActorEventPacket(pk) => pk,
            V729::ActorPickRequestPacket(pk) => pk,
            V729::AddActorPacket(pk) => pk,
            V729::AddBehaviourTreePacket(pk) => pk,
            V729::AddItemActorPacket(pk) => pk,
            V729::AddPaintingPacket(pk) => pk,
            V729::AddPlayerPacket(pk) => pk,
            V729::AddVolumeEntityPacket(pk) => pk,
            V729::AgentActionEventPacket(pk) => pk,
            V729::AgentAnimationPacket(pk) => pk,
            V729::AnimateEntityPacket(pk) => pk,
            V729::AnimatePacket(pk) => pk,
            V729::AnvilDamagePacket(pk) => pk,
            V729::AutomationClientConnectPacket(pk) => pk,
            V729::AvailableActorIdentifiersPacket(pk) => pk,
            V729::AvailableCommandsPacket(pk) => pk,
            V729::AwardAchievementPacket(pk) => pk,
            V729::BiomeDefinitionListPacket(pk) => pk,
            V729::BlockActorDataPacket(pk) => pk,
            V729::BlockEventPacket(pk) => pk,
            V729::BlockPickRequestPacket(pk) => pk,
            V729::BookEditPacket(pk) => pk,
            V729::BossEventPacket(pk) => pk,
            V729::CameraAimAssistPacket(pk) => pk,
            V729::CameraInstructionPacket(pk) => pk,
            V729::CameraPacket(pk) => pk,
            V729::CameraPresetsPacket(pk) => pk,
            V729::CameraShakePacket(pk) => pk,
            V729::ChangeDimensionPacket(pk) => pk,
            V729::ChangeMobPropertyPacket(pk) => pk,
            V729::ChunkRadiusUpdatedPacket(pk) => pk,
            V729::ClientBoundCloseFormPacket(pk) => pk,
            V729::ClientBoundDebugRendererPacket(pk) => pk,
            V729::ClientBoundMapItemDataPacket(pk) => pk,
            V729::ClientCacheBlobStatusPacket(pk) => pk,
            V729::ClientCacheMissResponsePacket(pk) => pk,
            V729::ClientCacheStatusPacket(pk) => pk,
            V729::ClientToServerHandshakePacket(pk) => pk,
            V729::CodeBuilderPacket(pk) => pk,
            V729::CodeBuilderSourcePacket(pk) => pk,
            V729::CommandBlockUpdatePacket(pk) => pk,
            V729::CommandOutputPacket(pk) => pk,
            V729::CommandRequestPacket(pk) => pk,
            V729::CompletedUsingItemPacket(pk) => pk,
            V729::CompressedBiomeDefinitionListPacket(pk) => pk,
            V729::ContainerClosePacket(pk) => pk,
            V729::ContainerOpenPacket(pk) => pk,
            V729::ContainerRegistryCleanupPacket(pk) => pk,
            V729::ContainerSetDataPacket(pk) => pk,
            V729::CorrectPlayerMovePredictionPacket(pk) => pk,
            V729::CraftingDataPacket(pk) => pk,
            V729::CreatePhotoPacket(pk) => pk,
            V729::CreativeContentPacket(pk) => pk,
            V729::CurrentStructureFeaturePacket(pk) => pk,
            V729::DeathInfoPacket(pk) => pk,
            V729::DebugInfoPacket(pk) => pk,
            V729::DimensionDataPacket(pk) => pk,
            V729::DisconnectPacket(pk) => pk,
            V729::EditorNetworkPacket(pk) => pk,
            V729::EduUriResourcePacket(pk) => pk,
            V729::EducationSettingsPacket(pk) => pk,
            V729::EmoteListPacket(pk) => pk,
            V729::EmotePacket(pk) => pk,
            V729::FeatureRegistryPacket(pk) => pk,
            V729::GameRulesChangedPacket(pk) => pk,
            V729::GameTestRequestPacket(pk) => pk,
            V729::GameTestResultsPacket(pk) => pk,
            V729::GuiDataPickItemPacket(pk) => pk,
            V729::HurtArmorPacket(pk) => pk,
            V729::InteractPacket(pk) => pk,
            V729::InventoryContentPacket(pk) => pk,
            V729::InventorySlotPacket(pk) => pk,
            V729::InventoryTransactionPacket(pk) => pk,
            V729::ItemComponentPacket(pk) => pk,
            V729::ItemStackRequestPacket(pk) => pk,
            V729::ItemStackResponsePacket(pk) => pk,
            V729::JigsawStructureDataPacket(pk) => pk,
            V729::LabTablePacket(pk) => pk,
            V729::LecternUpdatePacket(pk) => pk,
            V729::LegacyTelemetryEventPacket(pk) => pk,
            V729::LessonProgressPacket(pk) => pk,
            V729::LevelChunkPacket(pk) => pk,
            V729::LevelEventGenericPacket(pk) => pk,
            V729::LevelEventPacket(pk) => pk,
            V729::LevelSoundEventPacket(pk) => pk,
            V729::LevelSoundEventV1Packet(pk) => pk,
            V729::LevelSoundEventV2Packet(pk) => pk,
            V729::LoginPacket(pk) => pk,
            V729::MapCreateLockedCopyPacket(pk) => pk,
            V729::MapInfoRequestPacket(pk) => pk,
            V729::MobArmorEquipmentPacket(pk) => pk,
            V729::MobEffectPacket(pk) => pk,
            V729::MobEquipmentPacket(pk) => pk,
            V729::ModalFormRequestPacket(pk) => pk,
            V729::ModalFormResponsePacket(pk) => pk,
            V729::MotionPredictionHintsPacket(pk) => pk,
            V729::MoveActorAbsolutePacket(pk) => pk,
            V729::MoveActorDeltaPacket(pk) => pk,
            V729::MovePlayerPacket(pk) => pk,
            V729::MultiplayerSettingsPacket(pk) => pk,
            V729::NetworkChunkPublisherUpdatePacket(pk) => pk,
            V729::NetworkSettingsPacket(pk) => pk,
            V729::NetworkStackLatencyPacket(pk) => pk,
            V729::NpcDialoguePacket(pk) => pk,
            V729::NpcRequestPacket(pk) => pk,
            V729::OnScreenTextureAnimationPacket(pk) => pk,
            V729::OpenSignPacket(pk) => pk,
            V729::PacketViolationWarningPacket(pk) => pk,
            V729::PassengerJumpPacket(pk) => pk,
            V729::PhotoTransferPacket(pk) => pk,
            V729::PlaySoundPacket(pk) => pk,
            V729::PlayStatusPacket(pk) => pk,
            V729::PlayerActionPacket(pk) => pk,
            V729::PlayerArmorDamagePacket(pk) => pk,
            V729::PlayerAuthInputPacket(pk) => pk,
            V729::PlayerEnchantOptionsPacket(pk) => pk,
            V729::PlayerFogPacket(pk) => pk,
            V729::PlayerHotbarPacket(pk) => pk,
            V729::PlayerInputPacket(pk) => pk,
            V729::PlayerListPacket(pk) => pk,
            V729::PlayerSkinPacket(pk) => pk,
            V729::PlayerStartItemCooldownPacket(pk) => pk,
            V729::PlayerToggleCrafterSlotRequestPacket(pk) => pk,
            V729::PositionTrackingDBClientRequestPacket(pk) => pk,
            V729::PositionTrackingDBServerBroadcastPacket(pk) => pk,
            V729::PurchaseReceiptPacket(pk) => pk,
            V729::RefreshEntitlementsPacket(pk) => pk,
            V729::RemoveActorPacket(pk) => pk,
            V729::RemoveObjectivePacket(pk) => pk,
            V729::RemoveVolumeEntityPacket(pk) => pk,
            V729::RequestAbilityPacket(pk) => pk,
            V729::RequestChunkRadiusPacket(pk) => pk,
            V729::RequestNetworkSettingsPacket(pk) => pk,
            V729::RequestPermissionsPacket(pk) => pk,
            V729::ResourcePackChunkDataPacket(pk) => pk,
            V729::ResourcePackChunkRequestPacket(pk) => pk,
            V729::ResourcePackClientResponsePacket(pk) => pk,
            V729::ResourcePackDataInfoPacket(pk) => pk,
            V729::ResourcePackStackPacket(pk) => pk,
            V729::ResourcePacksInfoPacket(pk) => pk,
            V729::RespawnPacket(pk) => pk,
            V729::ScriptMessagePacket(pk) => pk,
            V729::ServerBoundDiagnosticsPacket(pk) => pk,
            V729::ServerBoundLoadingScreenPacket(pk) => pk,
            V729::ServerPlayerPostMovePositionPacket(pk) => pk,
            V729::ServerSettingsRequestPacket(pk) => pk,
            V729::ServerSettingsResponsePacket(pk) => pk,
            V729::ServerStatsPacket(pk) => pk,
            V729::ServerToClientHandshakePacket(pk) => pk,
            V729::SetActorDataPacket(pk) => pk,
            V729::SetActorLinkPacket(pk) => pk,
            V729::SetActorMotionPacket(pk) => pk,
            V729::SetCommandsEnabledPacket(pk) => pk,
            V729::SetDefaultGameTypePacket(pk) => pk,
            V729::SetDifficultyPacket(pk) => pk,
            V729::SetDisplayObjectivePacket(pk) => pk,
            V729::SetHealthPacket(pk) => pk,
            V729::SetHudPacket(pk) => pk,
            V729::SetLastHurtByPacket(pk) => pk,
            V729::SetLocalPlayerAsInitializedPacket(pk) => pk,
            V729::SetPlayerGameTypePacket(pk) => pk,
            V729::SetPlayerInventoryOptionsPacket(pk) => pk,
            V729::SetScorePacket(pk) => pk,
            V729::SetScoreboardIdentityPacket(pk) => pk,
            V729::SetSpawnPositionPacket(pk) => pk,
            V729::SetTimePacket(pk) => pk,
            V729::SetTitlePacket(pk) => pk,
            V729::SettingsCommandPacket(pk) => pk,
            V729::ShowCreditsPacket(pk) => pk,
            V729::ShowProfilePacket(pk) => pk,
            V729::ShowStoreOfferPacket(pk) => pk,
            V729::SimpleEventPacket(pk) => pk,
            V729::SimulationTypePacket(pk) => pk,
            V729::SpawnExperienceOrbPacket(pk) => pk,
            V729::SpawnParticleEffectPacket(pk) => pk,
            V729::StartGamePacket(pk) => pk,
            V729::StopSoundPacket(pk) => pk,
            V729::StructureBlockUpdatePacket(pk) => pk,
            V729::StructureDataRequestPacket(pk) => pk,
            V729::StructureDataResponsePacket(pk) => pk,
            V729::SubChunkPacket(pk) => pk,
            V729::SubChunkRequestPacket(pk) => pk,
            V729::SubClientLoginPacket(pk) => pk,
            V729::SyncActorPropertyPacket(pk) => pk,
            V729::TakeItemActorPacket(pk) => pk,
            V729::TextPacket(pk) => pk,
            V729::TickingAreaLoadStatusPacket(pk) => pk,
            V729::ToastRequestPacket(pk) => pk,
            V729::TransferPlayerPacket(pk) => pk,
            V729::TrimDataPacket(pk) => pk,
            V729::UnlockedRecipesPacket(pk) => pk,
            V729::UpdateAbilitiesPacket(pk) => pk,
            V729::UpdateAdventureSettingsPacket(pk) => pk,
            V729::UpdateAttributesPacket(pk) => pk,
            V729::UpdateBlockPacket(pk) => pk,
            V729::UpdateBlockSyncedPacket(pk) => pk,
            V729::UpdateClientInputLocksPacket(pk) => pk,
            V729::UpdateEquipPacket(pk) => pk,
            V729::UpdatePlayerGameTypePacket(pk) => pk,
            V729::UpdateSoftEnumPacket(pk) => pk,
            V729::UpdateSubChunkBlocksPacket(pk) => pk,
            V729::UpdateTradePacket(pk) => pk,
            V729::Unknown(pk) => pk,
        }
    }
}
