#![allow(unused, clippy::too_many_lines)]
use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_traits::ProtoVersionEnums;
use nexus_protocol_traits::ProtoVersionPackets;
use nexus_protocol_traits::ProtoVersionTypes;
#[derive(Clone, std::fmt::Debug)]
pub enum V818 {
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
    CameraAimAssistInstructionPacket(
        Box<<Self as ProtoVersionPackets>::CameraAimAssistInstructionPacket>,
    ),
    CameraAimAssistPacket(Box<<Self as ProtoVersionPackets>::CameraAimAssistPacket>),
    CameraAimAssistPresetsPacket(Box<<Self as ProtoVersionPackets>::CameraAimAssistPresetsPacket>),
    CameraInstructionPacket(Box<<Self as ProtoVersionPackets>::CameraInstructionPacket>),
    CameraPacket(Box<<Self as ProtoVersionPackets>::CameraPacket>),
    CameraPresetsPacket(Box<<Self as ProtoVersionPackets>::CameraPresetsPacket>),
    CameraShakePacket(Box<<Self as ProtoVersionPackets>::CameraShakePacket>),
    ChangeDimensionPacket(Box<<Self as ProtoVersionPackets>::ChangeDimensionPacket>),
    ChangeMobPropertyPacket(Box<<Self as ProtoVersionPackets>::ChangeMobPropertyPacket>),
    ChunkRadiusUpdatedPacket(Box<<Self as ProtoVersionPackets>::ChunkRadiusUpdatedPacket>),
    ClientBoundCloseFormPacket(Box<<Self as ProtoVersionPackets>::ClientBoundCloseFormPacket>),
    ClientBoundControlSchemeSetPacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket>,
    ),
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
    DebugDrawerPacket(Box<<Self as ProtoVersionPackets>::DebugDrawerPacket>),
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
    MovementEffectPacket(Box<<Self as ProtoVersionPackets>::MovementEffectPacket>),
    MovementPredictionSyncPacket(Box<<Self as ProtoVersionPackets>::MovementPredictionSyncPacket>),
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
    PhotoTransferPacket(Box<<Self as ProtoVersionPackets>::PhotoTransferPacket>),
    PlaySoundPacket(Box<<Self as ProtoVersionPackets>::PlaySoundPacket>),
    PlayStatusPacket(Box<<Self as ProtoVersionPackets>::PlayStatusPacket>),
    PlayerActionPacket(Box<<Self as ProtoVersionPackets>::PlayerActionPacket>),
    PlayerArmorDamagePacket(Box<<Self as ProtoVersionPackets>::PlayerArmorDamagePacket>),
    PlayerAuthInputPacket(Box<<Self as ProtoVersionPackets>::PlayerAuthInputPacket>),
    PlayerEnchantOptionsPacket(Box<<Self as ProtoVersionPackets>::PlayerEnchantOptionsPacket>),
    PlayerFogPacket(Box<<Self as ProtoVersionPackets>::PlayerFogPacket>),
    PlayerHotbarPacket(Box<<Self as ProtoVersionPackets>::PlayerHotbarPacket>),
    PlayerListPacket(Box<<Self as ProtoVersionPackets>::PlayerListPacket>),
    PlayerLocationPacket(Box<<Self as ProtoVersionPackets>::PlayerLocationPacket>),
    PlayerSkinPacket(Box<<Self as ProtoVersionPackets>::PlayerSkinPacket>),
    PlayerStartItemCooldownPacket(
        Box<<Self as ProtoVersionPackets>::PlayerStartItemCooldownPacket>,
    ),
    PlayerToggleCrafterSlotRequestPacket(
        Box<<Self as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket>,
    ),
    PlayerUpdateEntityOverridesPacket(
        Box<<Self as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket>,
    ),
    PlayerVideoCapturePacket(Box<<Self as ProtoVersionPackets>::PlayerVideoCapturePacket>),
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
    UpdateClientOptionsPacket(Box<<Self as ProtoVersionPackets>::UpdateClientOptionsPacket>),
    UpdateEquipPacket(Box<<Self as ProtoVersionPackets>::UpdateEquipPacket>),
    UpdatePlayerGameTypePacket(Box<<Self as ProtoVersionPackets>::UpdatePlayerGameTypePacket>),
    UpdateSoftEnumPacket(Box<<Self as ProtoVersionPackets>::UpdateSoftEnumPacket>),
    UpdateSubChunkBlocksPacket(Box<<Self as ProtoVersionPackets>::UpdateSubChunkBlocksPacket>),
    UpdateTradePacket(Box<<Self as ProtoVersionPackets>::UpdateTradePacket>),
    Unknown(Box<nexus_protocol_codec::UnknownPacket>),
}
impl nexus_protocol_codec::Packets for V818 {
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
            V818::ActorEventPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ActorPickRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorPickRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AddActorPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddActorPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AddBehaviourTreePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddBehaviourTreePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AddItemActorPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddItemActorPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AddPaintingPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPaintingPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AddPlayerPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPlayerPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AddVolumeEntityPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddVolumeEntityPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AgentActionEventPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentActionEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AgentAnimationPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentAnimationPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AnimateEntityPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimateEntityPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AnimatePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimatePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AnvilDamagePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnvilDamagePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AutomationClientConnectPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AutomationClientConnectPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AvailableActorIdentifiersPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableActorIdentifiersPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AvailableCommandsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableCommandsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::AwardAchievementPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AwardAchievementPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::BiomeDefinitionListPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BiomeDefinitionListPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::BlockActorDataPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockActorDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::BlockEventPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::BlockPickRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockPickRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::BookEditPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BookEditPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::BossEventPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BossEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CameraAimAssistInstructionPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistInstructionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CameraAimAssistPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CameraAimAssistPresetsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPresetsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CameraInstructionPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraInstructionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CameraPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CameraPresetsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPresetsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CameraShakePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraShakePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ChangeDimensionPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeDimensionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ChangeMobPropertyPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeMobPropertyPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ChunkRadiusUpdatedPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChunkRadiusUpdatedPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ClientBoundCloseFormPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundCloseFormPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ClientBoundControlSchemeSetPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundControlSchemeSetPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ClientBoundDebugRendererPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDebugRendererPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ClientBoundMapItemDataPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundMapItemDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ClientCacheBlobStatusPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheBlobStatusPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ClientCacheMissResponsePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheMissResponsePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ClientCacheStatusPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheStatusPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ClientToServerHandshakePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientToServerHandshakePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CodeBuilderPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CodeBuilderSourcePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderSourcePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CommandBlockUpdatePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandBlockUpdatePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CommandOutputPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandOutputPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CommandRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CompletedUsingItemPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CompletedUsingItemPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ContainerClosePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerClosePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ContainerOpenPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerOpenPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ContainerRegistryCleanupPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerRegistryCleanupPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ContainerSetDataPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerSetDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CorrectPlayerMovePredictionPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CorrectPlayerMovePredictionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CraftingDataPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CraftingDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CreatePhotoPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreatePhotoPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CreativeContentPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreativeContentPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::CurrentStructureFeaturePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CurrentStructureFeaturePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::DeathInfoPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DeathInfoPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::DebugDrawerPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugDrawerPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::DebugInfoPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugInfoPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::DimensionDataPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DimensionDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::DisconnectPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DisconnectPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::EditorNetworkPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EditorNetworkPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::EduUriResourcePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EduUriResourcePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::EducationSettingsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EducationSettingsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::EmoteListPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmoteListPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::EmotePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmotePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::FeatureRegistryPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(FeatureRegistryPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::GameRulesChangedPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameRulesChangedPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::GameTestRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::GameTestResultsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestResultsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::GuiDataPickItemPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GuiDataPickItemPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::HurtArmorPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(HurtArmorPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::InteractPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InteractPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::InventoryContentPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryContentPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::InventorySlotPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventorySlotPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::InventoryTransactionPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryTransactionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ItemComponentPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemComponentPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ItemStackRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ItemStackResponsePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackResponsePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::JigsawStructureDataPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(JigsawStructureDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::LabTablePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LabTablePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::LecternUpdatePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LecternUpdatePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::LegacyTelemetryEventPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LegacyTelemetryEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::LessonProgressPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LessonProgressPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::LevelChunkPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelChunkPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::LevelEventGenericPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventGenericPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::LevelEventPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::LevelSoundEventPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::LoginPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LoginPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::MapCreateLockedCopyPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapCreateLockedCopyPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::MapInfoRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapInfoRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::MobArmorEquipmentPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobArmorEquipmentPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::MobEffectPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEffectPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::MobEquipmentPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEquipmentPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ModalFormRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ModalFormResponsePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormResponsePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::MotionPredictionHintsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MotionPredictionHintsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::MoveActorAbsolutePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorAbsolutePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::MoveActorDeltaPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorDeltaPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::MovePlayerPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovePlayerPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::MovementEffectPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementEffectPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::MovementPredictionSyncPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementPredictionSyncPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::MultiplayerSettingsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MultiplayerSettingsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::NetworkChunkPublisherUpdatePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkChunkPublisherUpdatePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::NetworkSettingsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkSettingsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::NetworkStackLatencyPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkStackLatencyPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::NpcDialoguePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcDialoguePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::NpcRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::OnScreenTextureAnimationPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OnScreenTextureAnimationPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::OpenSignPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OpenSignPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PacketViolationWarningPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PacketViolationWarningPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PhotoTransferPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PhotoTransferPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlaySoundPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlaySoundPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayStatusPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayStatusPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerActionPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerActionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerArmorDamagePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerArmorDamagePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerAuthInputPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerAuthInputPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerEnchantOptionsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerEnchantOptionsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerFogPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerFogPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerHotbarPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerHotbarPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerListPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerListPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerLocationPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerLocationPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerSkinPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerSkinPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerStartItemCooldownPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerStartItemCooldownPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerToggleCrafterSlotRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PlayerToggleCrafterSlotRequestPacket
                            ),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerUpdateEntityOverridesPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerUpdateEntityOverridesPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PlayerVideoCapturePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerVideoCapturePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PositionTrackingDBClientRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBClientRequestPacket
                            ),
                            packet_id: <<V818 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PositionTrackingDBServerBroadcastPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBServerBroadcastPacket
                            ),
                            packet_id: <<V818 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::PurchaseReceiptPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PurchaseReceiptPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::RefreshEntitlementsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RefreshEntitlementsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::RemoveActorPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveActorPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::RemoveObjectivePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveObjectivePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::RemoveVolumeEntityPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveVolumeEntityPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::RequestAbilityPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestAbilityPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::RequestChunkRadiusPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestChunkRadiusPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::RequestNetworkSettingsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestNetworkSettingsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::RequestPermissionsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestPermissionsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ResourcePackChunkDataPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ResourcePackChunkRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ResourcePackClientResponsePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackClientResponsePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ResourcePackDataInfoPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackDataInfoPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ResourcePackStackPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackStackPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ResourcePacksInfoPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePacksInfoPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::RespawnPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RespawnPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ScriptMessagePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ScriptMessagePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ServerBoundDiagnosticsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDiagnosticsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ServerBoundLoadingScreenPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundLoadingScreenPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ServerPlayerPostMovePositionPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPlayerPostMovePositionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ServerSettingsRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ServerSettingsResponsePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsResponsePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ServerStatsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStatsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ServerToClientHandshakePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerToClientHandshakePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetActorDataPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetActorLinkPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorLinkPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetActorMotionPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorMotionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetCommandsEnabledPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetCommandsEnabledPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetDefaultGameTypePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDefaultGameTypePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetDifficultyPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDifficultyPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetDisplayObjectivePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDisplayObjectivePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetHealthPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHealthPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetHudPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHudPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetLastHurtByPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLastHurtByPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetLocalPlayerAsInitializedPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLocalPlayerAsInitializedPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetPlayerGameTypePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerGameTypePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetPlayerInventoryOptionsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerInventoryOptionsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetScorePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScorePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetScoreboardIdentityPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScoreboardIdentityPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetSpawnPositionPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetSpawnPositionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetTimePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTimePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SetTitlePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTitlePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SettingsCommandPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SettingsCommandPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ShowCreditsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowCreditsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ShowProfilePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowProfilePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ShowStoreOfferPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowStoreOfferPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SimpleEventPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimpleEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SimulationTypePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimulationTypePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SpawnExperienceOrbPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnExperienceOrbPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SpawnParticleEffectPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnParticleEffectPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::StartGamePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StartGamePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::StopSoundPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StopSoundPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::StructureBlockUpdatePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureBlockUpdatePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::StructureDataRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::StructureDataResponsePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataResponsePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SubChunkPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SubChunkRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SubClientLoginPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubClientLoginPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::SyncActorPropertyPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncActorPropertyPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::TakeItemActorPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TakeItemActorPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::TextPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TextPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::TickingAreaLoadStatusPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TickingAreaLoadStatusPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::ToastRequestPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ToastRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::TransferPlayerPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TransferPlayerPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::TrimDataPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TrimDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UnlockedRecipesPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UnlockedRecipesPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UpdateAbilitiesPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAbilitiesPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UpdateAdventureSettingsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAdventureSettingsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UpdateAttributesPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAttributesPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UpdateBlockPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UpdateBlockSyncedPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockSyncedPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UpdateClientInputLocksPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientInputLocksPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UpdateClientOptionsPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientOptionsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UpdateEquipPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateEquipPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UpdatePlayerGameTypePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdatePlayerGameTypePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UpdateSoftEnumPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSoftEnumPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UpdateSubChunkBlocksPacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSubChunkBlocksPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::UpdateTradePacket(pk) => {
                match <<V818 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateTradePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V818::Unknown(pk) => {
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
            <<V818 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ActorEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ActorPickRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorPickRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AddActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddActorPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AddBehaviourTreePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddBehaviourTreePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AddItemActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddItemActorPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AddPaintingPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPaintingPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AddPlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPlayerPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AddVolumeEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddVolumeEntityPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AgentActionEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentActionEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AgentAnimationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentAnimationPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AnimateEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimateEntityPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AnimatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimatePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AnvilDamagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnvilDamagePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AutomationClientConnectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AutomationClientConnectPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AvailableActorIdentifiersPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableActorIdentifiersPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AvailableCommandsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableCommandsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::AwardAchievementPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AwardAchievementPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::BiomeDefinitionListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BiomeDefinitionListPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::BlockActorDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockActorDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::BlockEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::BlockPickRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockPickRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::BookEditPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BookEditPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::BossEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BossEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CameraAimAssistInstructionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistInstructionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CameraAimAssistPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CameraAimAssistPresetsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPresetsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CameraInstructionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraInstructionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CameraPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CameraPresetsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPresetsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CameraShakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraShakePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ChangeDimensionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeDimensionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ChangeMobPropertyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeMobPropertyPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ChunkRadiusUpdatedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChunkRadiusUpdatedPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ClientBoundCloseFormPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundCloseFormPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ClientBoundControlSchemeSetPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundControlSchemeSetPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ClientBoundDebugRendererPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDebugRendererPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ClientBoundMapItemDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundMapItemDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ClientCacheBlobStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheBlobStatusPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ClientCacheMissResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheMissResponsePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ClientCacheStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheStatusPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ClientToServerHandshakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientToServerHandshakePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CodeBuilderPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CodeBuilderSourcePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderSourcePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CommandBlockUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandBlockUpdatePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CommandOutputPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandOutputPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CommandRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CompletedUsingItemPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CompletedUsingItemPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ContainerClosePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerClosePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ContainerOpenPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerOpenPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ContainerRegistryCleanupPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerRegistryCleanupPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ContainerSetDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerSetDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CorrectPlayerMovePredictionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CorrectPlayerMovePredictionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CraftingDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CraftingDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CreatePhotoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreatePhotoPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CreativeContentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreativeContentPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::CurrentStructureFeaturePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CurrentStructureFeaturePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::DeathInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DeathInfoPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::DebugDrawerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugDrawerPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::DebugInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugInfoPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::DimensionDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DimensionDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::DisconnectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DisconnectPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::EditorNetworkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EditorNetworkPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::EduUriResourcePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EduUriResourcePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::EducationSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EducationSettingsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::EmoteListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmoteListPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::EmotePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmotePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::FeatureRegistryPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(FeatureRegistryPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::GameRulesChangedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameRulesChangedPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::GameTestRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::GameTestResultsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestResultsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::GuiDataPickItemPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GuiDataPickItemPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::HurtArmorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(HurtArmorPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::InteractPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InteractPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::InventoryContentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryContentPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::InventorySlotPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventorySlotPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::InventoryTransactionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryTransactionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ItemComponentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemComponentPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ItemStackRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ItemStackResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackResponsePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::JigsawStructureDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(JigsawStructureDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::LabTablePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LabTablePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::LecternUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LecternUpdatePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::LegacyTelemetryEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LegacyTelemetryEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::LessonProgressPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LessonProgressPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::LevelChunkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelChunkPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::LevelEventGenericPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventGenericPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::LevelEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::LevelSoundEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::LoginPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LoginPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::MapCreateLockedCopyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapCreateLockedCopyPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::MapInfoRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapInfoRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::MobArmorEquipmentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobArmorEquipmentPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::MobEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEffectPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::MobEquipmentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEquipmentPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ModalFormRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ModalFormResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormResponsePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::MotionPredictionHintsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MotionPredictionHintsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::MoveActorAbsolutePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorAbsolutePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::MoveActorDeltaPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorDeltaPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::MovePlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovePlayerPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::MovementEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementEffectPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::MovementPredictionSyncPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementPredictionSyncPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::MultiplayerSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MultiplayerSettingsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::NetworkChunkPublisherUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkChunkPublisherUpdatePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::NetworkSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkSettingsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::NetworkStackLatencyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkStackLatencyPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::NpcDialoguePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcDialoguePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::NpcRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::OnScreenTextureAnimationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OnScreenTextureAnimationPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::OpenSignPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OpenSignPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PacketViolationWarningPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PacketViolationWarningPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PhotoTransferPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PhotoTransferPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlaySoundPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlaySoundPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayStatusPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerActionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerActionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerArmorDamagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerArmorDamagePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerAuthInputPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerAuthInputPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerEnchantOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerEnchantOptionsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerFogPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerFogPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerHotbarPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerHotbarPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerListPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerLocationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerLocationPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerSkinPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerSkinPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerStartItemCooldownPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerStartItemCooldownPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerToggleCrafterSlotRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PlayerToggleCrafterSlotRequestPacket
                            ),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerUpdateEntityOverridesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerUpdateEntityOverridesPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PlayerVideoCapturePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerVideoCapturePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PositionTrackingDBClientRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBClientRequestPacket
                            ),
                            packet_id: <<V818 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PositionTrackingDBServerBroadcastPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBServerBroadcastPacket
                            ),
                            packet_id: <<V818 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::PurchaseReceiptPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PurchaseReceiptPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::RefreshEntitlementsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RefreshEntitlementsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::RemoveActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveActorPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::RemoveObjectivePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveObjectivePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::RemoveVolumeEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveVolumeEntityPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::RequestAbilityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestAbilityPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::RequestChunkRadiusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestChunkRadiusPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::RequestNetworkSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestNetworkSettingsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::RequestPermissionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestPermissionsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ResourcePackChunkDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ResourcePackChunkRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ResourcePackClientResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackClientResponsePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ResourcePackDataInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackDataInfoPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ResourcePackStackPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackStackPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ResourcePacksInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePacksInfoPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::RespawnPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RespawnPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ScriptMessagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ScriptMessagePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ServerBoundDiagnosticsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDiagnosticsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ServerBoundLoadingScreenPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundLoadingScreenPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ServerPlayerPostMovePositionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPlayerPostMovePositionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ServerSettingsRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ServerSettingsResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsResponsePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ServerStatsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStatsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ServerToClientHandshakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerToClientHandshakePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetActorDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetActorLinkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorLinkPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetActorMotionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorMotionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetCommandsEnabledPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetCommandsEnabledPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetDefaultGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDefaultGameTypePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetDifficultyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDifficultyPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetDisplayObjectivePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDisplayObjectivePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetHealthPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHealthPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetHudPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHudPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetLastHurtByPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLastHurtByPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetLocalPlayerAsInitializedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLocalPlayerAsInitializedPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetPlayerGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerGameTypePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetPlayerInventoryOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerInventoryOptionsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetScorePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScorePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetScoreboardIdentityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScoreboardIdentityPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetSpawnPositionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetSpawnPositionPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetTimePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTimePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SetTitlePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTitlePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SettingsCommandPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SettingsCommandPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ShowCreditsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowCreditsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ShowProfilePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowProfilePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ShowStoreOfferPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowStoreOfferPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SimpleEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimpleEventPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SimulationTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimulationTypePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SpawnExperienceOrbPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnExperienceOrbPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SpawnParticleEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnParticleEffectPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::StartGamePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StartGamePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::StopSoundPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StopSoundPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::StructureBlockUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureBlockUpdatePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::StructureDataRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::StructureDataResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataResponsePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SubChunkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SubChunkRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SubClientLoginPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubClientLoginPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::SyncActorPropertyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncActorPropertyPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::TakeItemActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TakeItemActorPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::TextPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TextPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::TickingAreaLoadStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TickingAreaLoadStatusPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::ToastRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ToastRequestPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::TransferPlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TransferPlayerPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::TrimDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TrimDataPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UnlockedRecipesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UnlockedRecipesPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UpdateAbilitiesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAbilitiesPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UpdateAdventureSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAdventureSettingsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UpdateAttributesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAttributesPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UpdateBlockPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UpdateBlockSyncedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockSyncedPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UpdateClientInputLocksPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientInputLocksPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UpdateClientOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientOptionsPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UpdateEquipPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateEquipPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UpdatePlayerGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdatePlayerGameTypePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UpdateSoftEnumPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSoftEnumPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UpdateSubChunkBlocksPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSubChunkBlocksPacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V818 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V818 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V818::UpdateTradePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateTradePacket),
                            packet_id: <<V818 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID,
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
                V818::Unknown(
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
                V818::ActorEventPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ActorPickRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AddActorPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AddBehaviourTreePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AddItemActorPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AddPaintingPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AddPlayerPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AddVolumeEntityPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AgentActionEventPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AgentAnimationPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AnimateEntityPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AnimatePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AnvilDamagePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AutomationClientConnectPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AvailableActorIdentifiersPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AvailableCommandsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::AwardAchievementPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::BiomeDefinitionListPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::BlockActorDataPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::BlockEventPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::BlockPickRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::BookEditPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::BossEventPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CameraAimAssistInstructionPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CameraAimAssistPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CameraAimAssistPresetsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CameraInstructionPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CameraPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CameraPresetsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CameraShakePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ChangeDimensionPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ChangeMobPropertyPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ChunkRadiusUpdatedPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ClientBoundCloseFormPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ClientBoundControlSchemeSetPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ClientBoundDebugRendererPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ClientBoundMapItemDataPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ClientCacheBlobStatusPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ClientCacheMissResponsePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ClientCacheStatusPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ClientToServerHandshakePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CodeBuilderPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CodeBuilderSourcePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CommandBlockUpdatePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CommandOutputPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CommandRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CompletedUsingItemPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ContainerClosePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ContainerOpenPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ContainerRegistryCleanupPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ContainerSetDataPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CorrectPlayerMovePredictionPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CraftingDataPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CreatePhotoPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CreativeContentPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::CurrentStructureFeaturePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::DeathInfoPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::DebugDrawerPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::DebugInfoPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::DimensionDataPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::DisconnectPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::EditorNetworkPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::EduUriResourcePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::EducationSettingsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::EmoteListPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::EmotePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::FeatureRegistryPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::GameRulesChangedPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::GameTestRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::GameTestResultsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::GuiDataPickItemPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::HurtArmorPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::InteractPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::InventoryContentPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::InventorySlotPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::InventoryTransactionPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ItemComponentPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ItemStackRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ItemStackResponsePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::JigsawStructureDataPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::LabTablePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::LecternUpdatePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::LegacyTelemetryEventPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::LessonProgressPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::LevelChunkPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::LevelEventGenericPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::LevelEventPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::LevelSoundEventPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::LoginPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::MapCreateLockedCopyPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::MapInfoRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::MobArmorEquipmentPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::MobEffectPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::MobEquipmentPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ModalFormRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ModalFormResponsePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::MotionPredictionHintsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::MoveActorAbsolutePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::MoveActorDeltaPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::MovePlayerPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::MovementEffectPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::MovementPredictionSyncPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::MultiplayerSettingsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::NetworkChunkPublisherUpdatePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::NetworkSettingsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::NetworkStackLatencyPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::NpcDialoguePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::NpcRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::OnScreenTextureAnimationPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::OpenSignPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PacketViolationWarningPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PhotoTransferPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlaySoundPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayStatusPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerActionPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerArmorDamagePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerAuthInputPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerEnchantOptionsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerFogPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerHotbarPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerListPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerLocationPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerSkinPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerStartItemCooldownPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerToggleCrafterSlotRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerUpdateEntityOverridesPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PlayerVideoCapturePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PositionTrackingDBClientRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PositionTrackingDBServerBroadcastPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::PurchaseReceiptPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::RefreshEntitlementsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::RemoveActorPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::RemoveObjectivePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::RemoveVolumeEntityPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::RequestAbilityPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::RequestChunkRadiusPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::RequestNetworkSettingsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::RequestPermissionsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ResourcePackChunkDataPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ResourcePackChunkRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ResourcePackClientResponsePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ResourcePackDataInfoPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ResourcePackStackPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ResourcePacksInfoPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::RespawnPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ScriptMessagePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ServerBoundDiagnosticsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ServerBoundLoadingScreenPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ServerPlayerPostMovePositionPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ServerSettingsRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ServerSettingsResponsePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ServerStatsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ServerToClientHandshakePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetActorDataPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetActorLinkPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetActorMotionPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetCommandsEnabledPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetDefaultGameTypePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetDifficultyPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetDisplayObjectivePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetHealthPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetHudPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetLastHurtByPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetLocalPlayerAsInitializedPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetPlayerGameTypePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetPlayerInventoryOptionsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetScorePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetScoreboardIdentityPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetSpawnPositionPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetTimePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SetTitlePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SettingsCommandPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ShowCreditsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ShowProfilePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ShowStoreOfferPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SimpleEventPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SimulationTypePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SpawnExperienceOrbPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SpawnParticleEffectPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::StartGamePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::StopSoundPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::StructureBlockUpdatePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::StructureDataRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::StructureDataResponsePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SubChunkPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SubChunkRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SubClientLoginPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::SyncActorPropertyPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::TakeItemActorPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::TextPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::TickingAreaLoadStatusPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::ToastRequestPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::TransferPlayerPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::TrimDataPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UnlockedRecipesPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UpdateAbilitiesPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UpdateAdventureSettingsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UpdateAttributesPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UpdateBlockPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UpdateBlockSyncedPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UpdateClientInputLocksPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UpdateClientOptionsPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UpdateEquipPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UpdatePlayerGameTypePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UpdateSoftEnumPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UpdateSubChunkBlocksPacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::UpdateTradePacket(pk) => {
                    <<V818 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V818::Unknown(pk) => pk.buf.len(),
            }
    }
    #[inline]
    fn id(&self) -> u16 {
        match self {
            V818::ActorEventPacket(_) => {
                <<V818 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ActorPickRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AddActorPacket(_) => {
                <<V818 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AddBehaviourTreePacket(_) => {
                <<V818 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AddItemActorPacket(_) => {
                <<V818 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AddPaintingPacket(_) => {
                <<V818 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AddPlayerPacket(_) => {
                <<V818 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AddVolumeEntityPacket(_) => {
                <<V818 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AgentActionEventPacket(_) => {
                <<V818 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AgentAnimationPacket(_) => {
                <<V818 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AnimateEntityPacket(_) => {
                <<V818 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AnimatePacket(_) => {
                <<V818 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AnvilDamagePacket(_) => {
                <<V818 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AutomationClientConnectPacket(_) => {
                <<V818 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AvailableActorIdentifiersPacket(_) => {
                <<V818 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AvailableCommandsPacket(_) => {
                <<V818 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::AwardAchievementPacket(_) => {
                <<V818 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::BiomeDefinitionListPacket(_) => {
                <<V818 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::BlockActorDataPacket(_) => {
                <<V818 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::BlockEventPacket(_) => {
                <<V818 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::BlockPickRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::BookEditPacket(_) => {
                <<V818 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::BossEventPacket(_) => {
                <<V818 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CameraAimAssistInstructionPacket(_) => {
                <<V818 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CameraAimAssistPacket(_) => {
                <<V818 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CameraAimAssistPresetsPacket(_) => {
                <<V818 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CameraInstructionPacket(_) => {
                <<V818 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CameraPacket(_) => {
                <<V818 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CameraPresetsPacket(_) => {
                <<V818 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CameraShakePacket(_) => {
                <<V818 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ChangeDimensionPacket(_) => {
                <<V818 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ChangeMobPropertyPacket(_) => {
                <<V818 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ChunkRadiusUpdatedPacket(_) => {
                <<V818 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ClientBoundCloseFormPacket(_) => {
                <<V818 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ClientBoundControlSchemeSetPacket(_) => {
                <<V818 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ClientBoundDebugRendererPacket(_) => {
                <<V818 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ClientBoundMapItemDataPacket(_) => {
                <<V818 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ClientCacheBlobStatusPacket(_) => {
                <<V818 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ClientCacheMissResponsePacket(_) => {
                <<V818 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ClientCacheStatusPacket(_) => {
                <<V818 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ClientToServerHandshakePacket(_) => {
                <<V818 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CodeBuilderPacket(_) => {
                <<V818 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CodeBuilderSourcePacket(_) => {
                <<V818 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CommandBlockUpdatePacket(_) => {
                <<V818 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CommandOutputPacket(_) => {
                <<V818 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CommandRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CompletedUsingItemPacket(_) => {
                <<V818 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ContainerClosePacket(_) => {
                <<V818 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ContainerOpenPacket(_) => {
                <<V818 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ContainerRegistryCleanupPacket(_) => {
                <<V818 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ContainerSetDataPacket(_) => {
                <<V818 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CorrectPlayerMovePredictionPacket(_) => {
                <<V818 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CraftingDataPacket(_) => {
                <<V818 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CreatePhotoPacket(_) => {
                <<V818 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CreativeContentPacket(_) => {
                <<V818 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::CurrentStructureFeaturePacket(_) => {
                <<V818 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::DeathInfoPacket(_) => {
                <<V818 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::DebugDrawerPacket(_) => {
                <<V818 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::DebugInfoPacket(_) => {
                <<V818 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::DimensionDataPacket(_) => {
                <<V818 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::DisconnectPacket(_) => {
                <<V818 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::EditorNetworkPacket(_) => {
                <<V818 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::EduUriResourcePacket(_) => {
                <<V818 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::EducationSettingsPacket(_) => {
                <<V818 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::EmoteListPacket(_) => {
                <<V818 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::EmotePacket(_) => {
                <<V818 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::FeatureRegistryPacket(_) => {
                <<V818 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::GameRulesChangedPacket(_) => {
                <<V818 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::GameTestRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::GameTestResultsPacket(_) => {
                <<V818 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::GuiDataPickItemPacket(_) => {
                <<V818 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::HurtArmorPacket(_) => {
                <<V818 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::InteractPacket(_) => {
                <<V818 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::InventoryContentPacket(_) => {
                <<V818 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::InventorySlotPacket(_) => {
                <<V818 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::InventoryTransactionPacket(_) => {
                <<V818 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ItemComponentPacket(_) => {
                <<V818 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ItemStackRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ItemStackResponsePacket(_) => {
                <<V818 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::JigsawStructureDataPacket(_) => {
                <<V818 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::LabTablePacket(_) => {
                <<V818 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::LecternUpdatePacket(_) => {
                <<V818 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::LegacyTelemetryEventPacket(_) => {
                <<V818 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::LessonProgressPacket(_) => {
                <<V818 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::LevelChunkPacket(_) => {
                <<V818 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::LevelEventGenericPacket(_) => {
                <<V818 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::LevelEventPacket(_) => {
                <<V818 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::LevelSoundEventPacket(_) => {
                <<V818 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::LoginPacket(_) => {
                <<V818 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::MapCreateLockedCopyPacket(_) => {
                <<V818 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::MapInfoRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::MobArmorEquipmentPacket(_) => {
                <<V818 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::MobEffectPacket(_) => {
                <<V818 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::MobEquipmentPacket(_) => {
                <<V818 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ModalFormRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ModalFormResponsePacket(_) => {
                <<V818 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::MotionPredictionHintsPacket(_) => {
                <<V818 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::MoveActorAbsolutePacket(_) => {
                <<V818 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::MoveActorDeltaPacket(_) => {
                <<V818 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::MovePlayerPacket(_) => {
                <<V818 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::MovementEffectPacket(_) => {
                <<V818 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::MovementPredictionSyncPacket(_) => {
                <<V818 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::MultiplayerSettingsPacket(_) => {
                <<V818 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::NetworkChunkPublisherUpdatePacket(_) => {
                <<V818 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::NetworkSettingsPacket(_) => {
                <<V818 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::NetworkStackLatencyPacket(_) => {
                <<V818 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::NpcDialoguePacket(_) => {
                <<V818 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::NpcRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::OnScreenTextureAnimationPacket(_) => {
                <<V818 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::OpenSignPacket(_) => {
                <<V818 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PacketViolationWarningPacket(_) => {
                <<V818 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PhotoTransferPacket(_) => {
                <<V818 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlaySoundPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayStatusPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerActionPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerArmorDamagePacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerAuthInputPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerEnchantOptionsPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerFogPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerHotbarPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerListPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerLocationPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerSkinPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerStartItemCooldownPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerToggleCrafterSlotRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerUpdateEntityOverridesPacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PlayerVideoCapturePacket(_) => {
                <<V818 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PositionTrackingDBClientRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PositionTrackingDBServerBroadcastPacket(_) => {
                <<V818 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::PurchaseReceiptPacket(_) => {
                <<V818 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::RefreshEntitlementsPacket(_) => {
                <<V818 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::RemoveActorPacket(_) => {
                <<V818 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::RemoveObjectivePacket(_) => {
                <<V818 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::RemoveVolumeEntityPacket(_) => {
                <<V818 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::RequestAbilityPacket(_) => {
                <<V818 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::RequestChunkRadiusPacket(_) => {
                <<V818 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::RequestNetworkSettingsPacket(_) => {
                <<V818 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::RequestPermissionsPacket(_) => {
                <<V818 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ResourcePackChunkDataPacket(_) => {
                <<V818 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ResourcePackChunkRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ResourcePackClientResponsePacket(_) => {
                <<V818 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ResourcePackDataInfoPacket(_) => {
                <<V818 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ResourcePackStackPacket(_) => {
                <<V818 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ResourcePacksInfoPacket(_) => {
                <<V818 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::RespawnPacket(_) => {
                <<V818 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ScriptMessagePacket(_) => {
                <<V818 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ServerBoundDiagnosticsPacket(_) => {
                <<V818 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ServerBoundLoadingScreenPacket(_) => {
                <<V818 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ServerPlayerPostMovePositionPacket(_) => {
                <<V818 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ServerSettingsRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ServerSettingsResponsePacket(_) => {
                <<V818 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ServerStatsPacket(_) => {
                <<V818 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ServerToClientHandshakePacket(_) => {
                <<V818 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetActorDataPacket(_) => {
                <<V818 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetActorLinkPacket(_) => {
                <<V818 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetActorMotionPacket(_) => {
                <<V818 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetCommandsEnabledPacket(_) => {
                <<V818 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetDefaultGameTypePacket(_) => {
                <<V818 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetDifficultyPacket(_) => {
                <<V818 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetDisplayObjectivePacket(_) => {
                <<V818 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetHealthPacket(_) => {
                <<V818 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetHudPacket(_) => {
                <<V818 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetLastHurtByPacket(_) => {
                <<V818 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetLocalPlayerAsInitializedPacket(_) => {
                <<V818 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetPlayerGameTypePacket(_) => {
                <<V818 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetPlayerInventoryOptionsPacket(_) => {
                <<V818 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetScorePacket(_) => {
                <<V818 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetScoreboardIdentityPacket(_) => {
                <<V818 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetSpawnPositionPacket(_) => {
                <<V818 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetTimePacket(_) => {
                <<V818 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SetTitlePacket(_) => {
                <<V818 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SettingsCommandPacket(_) => {
                <<V818 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ShowCreditsPacket(_) => {
                <<V818 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ShowProfilePacket(_) => {
                <<V818 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ShowStoreOfferPacket(_) => {
                <<V818 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SimpleEventPacket(_) => {
                <<V818 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SimulationTypePacket(_) => {
                <<V818 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SpawnExperienceOrbPacket(_) => {
                <<V818 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SpawnParticleEffectPacket(_) => {
                <<V818 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::StartGamePacket(_) => {
                <<V818 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::StopSoundPacket(_) => {
                <<V818 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::StructureBlockUpdatePacket(_) => {
                <<V818 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::StructureDataRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::StructureDataResponsePacket(_) => {
                <<V818 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SubChunkPacket(_) => {
                <<V818 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SubChunkRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SubClientLoginPacket(_) => {
                <<V818 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::SyncActorPropertyPacket(_) => {
                <<V818 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::TakeItemActorPacket(_) => {
                <<V818 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::TextPacket(_) => {
                <<V818 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::TickingAreaLoadStatusPacket(_) => {
                <<V818 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::ToastRequestPacket(_) => {
                <<V818 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::TransferPlayerPacket(_) => {
                <<V818 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::TrimDataPacket(_) => {
                <<V818 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UnlockedRecipesPacket(_) => {
                <<V818 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UpdateAbilitiesPacket(_) => {
                <<V818 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UpdateAdventureSettingsPacket(_) => {
                <<V818 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UpdateAttributesPacket(_) => {
                <<V818 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UpdateBlockPacket(_) => {
                <<V818 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UpdateBlockSyncedPacket(_) => {
                <<V818 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UpdateClientInputLocksPacket(_) => {
                <<V818 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UpdateClientOptionsPacket(_) => {
                <<V818 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UpdateEquipPacket(_) => {
                <<V818 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UpdatePlayerGameTypePacket(_) => {
                <<V818 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UpdateSoftEnumPacket(_) => {
                <<V818 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UpdateSubChunkBlocksPacket(_) => {
                <<V818 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID
            }
            V818::UpdateTradePacket(_) => {
                <<V818 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID
            }
            V818::Unknown(pk) => pk.id,
        }
    }
}
impl ProtoVersionPackets for V818 {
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
        nexus_protocol_v800::packets::BiomeDefinitionListPacket<Self>;
    type BlockActorDataPacket = nexus_protocol_v662::packets::BlockActorDataPacket<Self>;
    type BlockEventPacket = nexus_protocol_v662::packets::BlockEventPacket<Self>;
    type BlockPickRequestPacket =
        nexus_protocol_v662::packets::BlockPickRequestPacket<Self>;
    type BookEditPacket = nexus_protocol_v662::packets::BookEditPacket<Self>;
    type BossEventPacket = nexus_protocol_v662::packets::BossEventPacket<Self>;
    type CameraAimAssistActorPriorityPacket = ();
    type CameraAimAssistInstructionPacket =
        nexus_protocol_v776::packets::CameraAimAssistInstructionPacket<Self>;
    type CameraAimAssistPacket = nexus_protocol_v766::packets::CameraAimAssistPacket<Self>;
    type CameraAimAssistPresetsPacket =
        nexus_protocol_v800::packets::CameraAimAssistPresetsPacket<Self>;
    type CameraInstructionPacket = crate::packets::CameraInstructionPacket<Self>;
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
    type ClientBoundControlSchemeSetPacket =
        nexus_protocol_v800::packets::ClientBoundControlSchemeSetPacket<Self>;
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
        nexus_protocol_v776::packets::CommandBlockUpdatePacket<Self>;
    type CommandOutputPacket = nexus_protocol_v662::packets::CommandOutputPacket<Self>;
    type CommandRequestPacket = nexus_protocol_v662::packets::CommandRequestPacket<Self>;
    type CompletedUsingItemPacket =
        nexus_protocol_v662::packets::CompletedUsingItemPacket<Self>;
    type CompressedBiomeDefinitionListPacket = ();
    type ContainerClosePacket = nexus_protocol_v685::packets::ContainerClosePacket<Self>;
    type ContainerOpenPacket = nexus_protocol_v662::packets::ContainerOpenPacket<Self>;
    type ContainerRegistryCleanupPacket =
        nexus_protocol_v729::packets::ContainerRegistryCleanupPacket<Self>;
    type ContainerSetDataPacket =
        nexus_protocol_v662::packets::ContainerSetDataPacket<Self>;
    type CorrectPlayerMovePredictionPacket =
        nexus_protocol_v671::packets::CorrectPlayerMovePredictionPacket<Self>;
    type CraftingDataPacket = nexus_protocol_v662::packets::CraftingDataPacket<Self>;
    type CreatePhotoPacket = nexus_protocol_v662::packets::CreatePhotoPacket;
    type CreativeContentPacket = nexus_protocol_v776::packets::CreativeContentPacket<Self>;
    type CurrentStructureFeaturePacket =
        nexus_protocol_v712::packets::CurrentStructureFeaturePacket;
    type DeathInfoPacket = nexus_protocol_v662::packets::DeathInfoPacket;
    type DebugDrawerPacket = crate::packets::DebugDrawerPacket<Self>;
    type DebugInfoPacket = nexus_protocol_v662::packets::DebugInfoPacket<Self>;
    type DimensionDataPacket = nexus_protocol_v662::packets::DimensionDataPacket<Self>;
    type DisconnectPacket = nexus_protocol_v712::packets::DisconnectPacket<Self>;
    type EditorNetworkPacket = nexus_protocol_v662::packets::EditorNetworkPacket;
    type EduUriResourcePacket = nexus_protocol_v662::packets::EduUriResourcePacket<Self>;
    type EducationSettingsPacket =
        nexus_protocol_v662::packets::EducationSettingsPacket<Self>;
    type EmoteListPacket = nexus_protocol_v662::packets::EmoteListPacket<Self>;
    type EmotePacket = nexus_protocol_v729::packets::EmotePacket<Self>;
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
    type InventoryContentPacket =
        nexus_protocol_v748::packets::InventoryContentPacket<Self>;
    type InventorySlotPacket = nexus_protocol_v748::packets::InventorySlotPacket<Self>;
    type InventoryTransactionPacket =
        nexus_protocol_v662::packets::InventoryTransactionPacket<Self>;
    type ItemComponentPacket = nexus_protocol_v776::packets::ItemComponentPacket<Self>;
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
    type LevelSoundEventPacket = nexus_protocol_v786::packets::LevelSoundEventPacket<Self>;
    type LevelSoundEventV1Packet = ();
    type LevelSoundEventV2Packet = ();
    type LocatorBarPacket = ();
    type LoginPacket = nexus_protocol_v662::packets::LoginPacket;
    type MapCreateLockedCopyPacket =
        nexus_protocol_v662::packets::MapCreateLockedCopyPacket<Self>;
    type MapInfoRequestPacket = nexus_protocol_v662::packets::MapInfoRequestPacket<Self>;
    type MobArmorEquipmentPacket =
        nexus_protocol_v712::packets::MobArmorEquipmentPacket<Self>;
    type MobEffectPacket = nexus_protocol_v748::packets::MobEffectPacket<Self>;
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
    type MovementEffectPacket = nexus_protocol_v748::packets::MovementEffectPacket<Self>;
    type MovementPredictionSyncPacket =
        nexus_protocol_v786::packets::MovementPredictionSyncPacket<Self>;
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
    type PassengerJumpPacket = ();
    type PhotoTransferPacket = nexus_protocol_v662::packets::PhotoTransferPacket<Self>;
    type PlaySoundPacket = nexus_protocol_v662::packets::PlaySoundPacket<Self>;
    type PlayStatusPacket = nexus_protocol_v662::packets::PlayStatusPacket<Self>;
    type PlayerActionPacket = nexus_protocol_v662::packets::PlayerActionPacket<Self>;
    type PlayerArmorDamagePacket = nexus_protocol_v712::packets::PlayerArmorDamagePacket;
    type PlayerAuthInputPacket = nexus_protocol_v766::packets::PlayerAuthInputPacket<Self>;
    type PlayerEnchantOptionsPacket =
        nexus_protocol_v662::packets::PlayerEnchantOptionsPacket<Self>;
    type PlayerFogPacket = nexus_protocol_v662::packets::PlayerFogPacket;
    type PlayerHotbarPacket = nexus_protocol_v662::packets::PlayerHotbarPacket<Self>;
    type PlayerInputPacket = ();
    type PlayerListPacket = nexus_protocol_v800::packets::PlayerListPacket<Self>;
    type PlayerLocationPacket = nexus_protocol_v800::packets::PlayerLocationPacket;
    type PlayerSkinPacket = nexus_protocol_v662::packets::PlayerSkinPacket<Self>;
    type PlayerStartItemCooldownPacket =
        nexus_protocol_v662::packets::PlayerStartItemCooldownPacket;
    type PlayerToggleArmorVisibilityRequestPacket = ();
    type PlayerToggleCrafterSlotRequestPacket =
        nexus_protocol_v662::packets::PlayerToggleCrafterSlotRequestPacket;
    type PlayerUpdateEntityOverridesPacket =
        nexus_protocol_v786::packets::PlayerUpdateEntityOverridesPacket<Self>;
    type PlayerVideoCapturePacket = nexus_protocol_v786::packets::PlayerVideoCapturePacket;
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
    type StartGamePacket = nexus_protocol_v776::packets::StartGamePacket<Self>;
    type StopSoundPacket = nexus_protocol_v712::packets::StopSoundPacket;
    type StructureBlockUpdatePacket =
        nexus_protocol_v662::packets::StructureBlockUpdatePacket<Self>;
    type StructureDataRequestPacket =
        nexus_protocol_v662::packets::StructureDataRequestPacket<Self>;
    type StructureDataResponsePacket =
        nexus_protocol_v662::packets::StructureDataResponsePacket<Self>;
    type SubChunkPacket = crate::packets::SubChunkPacket<Self>;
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
    type TransferPlayerPacket = nexus_protocol_v729::packets::TransferPlayerPacket;
    type TrimDataPacket = nexus_protocol_v662::packets::TrimDataPacket;
    type UnlockedRecipesPacket = nexus_protocol_v662::packets::UnlockedRecipesPacket;
    type UpdateAbilitiesPacket = nexus_protocol_v662::packets::UpdateAbilitiesPacket<Self>;
    type UpdateAdventureSettingsPacket =
        nexus_protocol_v662::packets::UpdateAdventureSettingsPacket<Self>;
    type UpdateAttributesPacket =
        nexus_protocol_v729::packets::UpdateAttributesPacket<Self>;
    type UpdateBlockPacket = nexus_protocol_v662::packets::UpdateBlockPacket<Self>;
    type UpdateBlockSyncedPacket =
        nexus_protocol_v662::packets::UpdateBlockSyncedPacket<Self>;
    type UpdateClientInputLocksPacket =
        nexus_protocol_v662::packets::UpdateClientInputLocksPacket;
    type UpdateClientOptionsPacket =
        nexus_protocol_v786::packets::UpdateClientOptionsPacket;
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
impl ProtoVersionTypes for V818 {
    type ActorLink = nexus_protocol_v712::types::ActorLink<Self>;
    type ActorRuntimeID = nexus_protocol_v662::types::ActorRuntimeID;
    type ActorUniqueID = nexus_protocol_v662::types::ActorUniqueID;
    type AdventureSettings = nexus_protocol_v662::types::AdventureSettings;
    type BaseDescription = nexus_protocol_v662::types::BaseDescription<Self>;
    type BaseGameVersion = nexus_protocol_v662::types::BaseGameVersion;
    type BiomeCappedSurfaceData = nexus_protocol_v800::types::BiomeCappedSurfaceData;
    type BiomeClimateData = nexus_protocol_v800::types::BiomeClimateData;
    type BiomeConditionalTransformationData =
        nexus_protocol_v800::types::BiomeConditionalTransformationData<Self>;
    type BiomeConsolidatedFeatureList =
        nexus_protocol_v800::types::BiomeConsolidatedFeatureList<Self>;
    type BiomeCoordinateData = nexus_protocol_v800::types::BiomeCoordinateData;
    type BiomeDefinition = nexus_protocol_v800::types::BiomeDefinition<Self>;
    type BiomeDefinitionChunkGenData =
        nexus_protocol_v800::types::BiomeDefinitionChunkGenData<Self>;
    type BiomeElementData = nexus_protocol_v800::types::BiomeElementData<Self>;
    type BiomeLegacyWorldGenRulesData =
        nexus_protocol_v800::types::BiomeLegacyWorldGenRulesData<Self>;
    type BiomeMesaSurfaceData = nexus_protocol_v800::types::BiomeMesaSurfaceData;
    type BiomeMountainParamsData = nexus_protocol_v800::types::BiomeMountainParamsData;
    type BiomeMultinoiseGenRulesData =
        nexus_protocol_v800::types::BiomeMultinoiseGenRulesData;
    type BiomeNoiseGradientSurfaceData = ();
    type BiomeOverworldGenRulesData =
        nexus_protocol_v800::types::BiomeOverworldGenRulesData<Self>;
    type BiomeReplacementData = ();
    type BiomeScatterParamData = nexus_protocol_v800::types::BiomeScatterParamData<Self>;
    type BiomeSurfaceBuilderData = ();
    type BiomeSurfaceMaterialAdjustmentData =
        nexus_protocol_v800::types::BiomeSurfaceMaterialAdjustmentData<Self>;
    type BiomeSurfaceMaterialData = nexus_protocol_v800::types::BiomeSurfaceMaterialData;
    type BiomeWeightedData = nexus_protocol_v800::types::BiomeWeightedData;
    type BiomeWeightedTemperatureData =
        nexus_protocol_v800::types::BiomeWeightedTemperatureData;
    type BlockPos = nexus_protocol_v662::types::BlockPos;
    type CameraAimAssistCategories =
        nexus_protocol_v766::types::CameraAimAssistCategories<Self>;
    type CameraAimAssistCategory =
        nexus_protocol_v766::types::CameraAimAssistCategory<Self>;
    type CameraAimAssistItemSettings =
        nexus_protocol_v766::types::CameraAimAssistItemSettings;
    type CameraAimAssistPreset = nexus_protocol_v766::types::CameraAimAssistPreset;
    type CameraAimAssistPresetDefinition =
        nexus_protocol_v776::types::CameraAimAssistPresetDefinition<Self>;
    type CameraAimAssistPriority = nexus_protocol_v766::types::CameraAimAssistPriority;
    type CameraPreset = crate::types::CameraPreset<Self>;
    type CameraPresets = nexus_protocol_v662::types::CameraPresets<Self>;
    type CameraSplineInstruction = ();
    type ChunkPos = nexus_protocol_v662::types::ChunkPos;
    type Color = nexus_protocol_v800::types::Color;
    type CommandOriginData = nexus_protocol_v662::types::CommandOriginData<Self>;
    type ContainerMixDataEntry = nexus_protocol_v662::types::ContainerMixDataEntry;
    type CraftingDataEntry = nexus_protocol_v662::types::CraftingDataEntry<Self>;
    type CraftingRecipeIngredient = ();
    type DataItem = nexus_protocol_v662::types::DataItem<Self>;
    type DebugShape = crate::types::DebugShape<Self>;
    type DimensionDefinitionGroup = nexus_protocol_v662::types::DimensionDefinitionGroup;
    type EduSharedUriResource = nexus_protocol_v662::types::EduSharedUriResource;
    type EducationLevelSettings = nexus_protocol_v662::types::EducationLevelSettings;
    type EntityNetID = nexus_protocol_v662::types::EntityNetID;
    type Experiments = nexus_protocol_v662::types::Experiments;
    type FullContainerName = nexus_protocol_v729::types::FullContainerName<Self>;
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
    type ItemStackResponseSlotInfo = nexus_protocol_v766::types::ItemStackResponseSlotInfo;
    type ItemUseOnEntityTransactionData =
        nexus_protocol_v662::types::ItemUseOnEntityTransactionData<Self>;
    type ItemUseTransactionData = nexus_protocol_v712::types::ItemUseTransactionData<Self>;
    type LevelSettings = crate::types::LevelSettings<Self>;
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
        nexus_protocol_v776::types::SerializedAbilitiesData<Self>;
    type SerializedSkin = nexus_protocol_v662::types::SerializedSkin<Self>;
    type ShapedRecipe = nexus_protocol_v685::types::ShapedRecipe<Self>;
    type ShapelessRecipe = nexus_protocol_v685::types::ShapelessRecipe<Self>;
    type ShulkerBoxRecipe = nexus_protocol_v748::types::ShulkerBoxRecipe<Self>;
    type SignedAudioContent = ();
    type SmithingTransformRecipe =
        nexus_protocol_v662::types::SmithingTransformRecipe<Self>;
    type SmithingTrimRecipe = nexus_protocol_v662::types::SmithingTrimRecipe<Self>;
    type SoundData = ();
    type SpawnSettings = nexus_protocol_v662::types::SpawnSettings<Self>;
    type StructureEditorData = nexus_protocol_v776::types::StructureEditorData<Self>;
    type StructureSettings = nexus_protocol_v662::types::StructureSettings<Self>;
    type SubChunkPos = nexus_protocol_v662::types::SubChunkPos;
    type SubChunkPosOffset = nexus_protocol_v662::types::SubChunkPosOffset;
    type SyncedPlayerMovementSettings = crate::types::SyncedPlayerMovementSettings;
    type WebSocketPacketData = nexus_protocol_v662::types::WebSocketPacketData;
}
impl ProtoVersionEnums for V818 {
    type AbilitiesIndex = nexus_protocol_v776::enums::AbilitiesIndex;
    type ActorBlockSyncMessageID = nexus_protocol_v662::enums::ActorBlockSyncMessageID;
    type ActorDamageCause = nexus_protocol_v662::enums::ActorDamageCause;
    type ActorDataIDs = nexus_protocol_v800::enums::ActorDataIDs;
    type ActorEvent = nexus_protocol_v662::enums::ActorEvent;
    type ActorFlags = crate::enums::ActorFlags;
    type ActorLinkType = nexus_protocol_v662::enums::ActorLinkType;
    type ActorType = nexus_protocol_v662::enums::ActorType;
    type AgentActionType = nexus_protocol_v662::enums::AgentActionType;
    type AimAssistAction = nexus_protocol_v729::enums::AimAssistAction;
    type AnimatedTextureType = nexus_protocol_v662::enums::AnimatedTextureType;
    type AnimationExpression = nexus_protocol_v662::enums::AnimationExpression;
    type AnimationMode = nexus_protocol_v662::enums::AnimationMode;
    type ArmSizeType = ();
    type AttributeModifierOperation =
        nexus_protocol_v662::enums::AttributeModifierOperation;
    type AttributeOperands = nexus_protocol_v662::enums::AttributeOperands;
    type AuthoritativeMovementMode = nexus_protocol_v748::enums::AuthoritativeMovementMode;
    type BookEditAction = nexus_protocol_v662::enums::BookEditAction;
    type BossEventUpdateType = nexus_protocol_v776::enums::BossEventUpdateType<Self>;
    type BuildPlatform = nexus_protocol_v662::enums::BuildPlatform;
    type CameraAimAssistOperation = nexus_protocol_v776::enums::CameraAimAssistOperation;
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
    type ControlScheme = nexus_protocol_v800::enums::ControlScheme;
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
    type HudElement = nexus_protocol_v786::enums::HudElement;
    type HudVisibility = nexus_protocol_v786::enums::HudVisibility;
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
    type ItemVersion = nexus_protocol_v776::enums::ItemVersion;
    type LabTableReactionType = nexus_protocol_v662::enums::LabTableReactionType;
    type LessonAction = nexus_protocol_v662::enums::LessonAction;
    type LevelEvent = nexus_protocol_v766::enums::LevelEvent;
    type LevelSoundEventType = crate::enums::LevelSoundEventType;
    type MinecraftPacketIds = nexus_protocol_v662::enums::MinecraftPacketIds;
    type Mirror = nexus_protocol_v662::enums::Mirror;
    type ModalFormCancelReason = nexus_protocol_v662::enums::ModalFormCancelReason;
    type MolangVersion = nexus_protocol_v662::enums::MolangVersion;
    type MovementEffectType = nexus_protocol_v748::enums::MovementEffectType;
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
    type ParticleType = nexus_protocol_v766::enums::ParticleType;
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
    type ServerAuthMovementMode = ();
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
impl ProtoVersion for V818 {
    const PROTOCOL_VERSION: u32 = 818u32;
    const PROTOCOL_BRANCH: &str = "r/21_u9";
    const GAME_VERSION: &str = "1.21.90";
    const RAKNET_VERSION: u8 = 11u8;
}
#[cfg(feature = "packet-dyn")]
impl AsRef<dyn nexus_protocol_codec::PacketDyn> for V818 {
    fn as_ref(&self) -> &dyn nexus_protocol_codec::PacketDyn {
        match self {
            V818::ActorEventPacket(pk) => pk.as_ref(),
            V818::ActorPickRequestPacket(pk) => pk.as_ref(),
            V818::AddActorPacket(pk) => pk.as_ref(),
            V818::AddBehaviourTreePacket(pk) => pk.as_ref(),
            V818::AddItemActorPacket(pk) => pk.as_ref(),
            V818::AddPaintingPacket(pk) => pk.as_ref(),
            V818::AddPlayerPacket(pk) => pk.as_ref(),
            V818::AddVolumeEntityPacket(pk) => pk.as_ref(),
            V818::AgentActionEventPacket(pk) => pk.as_ref(),
            V818::AgentAnimationPacket(pk) => pk.as_ref(),
            V818::AnimateEntityPacket(pk) => pk.as_ref(),
            V818::AnimatePacket(pk) => pk.as_ref(),
            V818::AnvilDamagePacket(pk) => pk.as_ref(),
            V818::AutomationClientConnectPacket(pk) => pk.as_ref(),
            V818::AvailableActorIdentifiersPacket(pk) => pk.as_ref(),
            V818::AvailableCommandsPacket(pk) => pk.as_ref(),
            V818::AwardAchievementPacket(pk) => pk.as_ref(),
            V818::BiomeDefinitionListPacket(pk) => pk.as_ref(),
            V818::BlockActorDataPacket(pk) => pk.as_ref(),
            V818::BlockEventPacket(pk) => pk.as_ref(),
            V818::BlockPickRequestPacket(pk) => pk.as_ref(),
            V818::BookEditPacket(pk) => pk.as_ref(),
            V818::BossEventPacket(pk) => pk.as_ref(),
            V818::CameraAimAssistInstructionPacket(pk) => pk.as_ref(),
            V818::CameraAimAssistPacket(pk) => pk.as_ref(),
            V818::CameraAimAssistPresetsPacket(pk) => pk.as_ref(),
            V818::CameraInstructionPacket(pk) => pk.as_ref(),
            V818::CameraPacket(pk) => pk.as_ref(),
            V818::CameraPresetsPacket(pk) => pk.as_ref(),
            V818::CameraShakePacket(pk) => pk.as_ref(),
            V818::ChangeDimensionPacket(pk) => pk.as_ref(),
            V818::ChangeMobPropertyPacket(pk) => pk.as_ref(),
            V818::ChunkRadiusUpdatedPacket(pk) => pk.as_ref(),
            V818::ClientBoundCloseFormPacket(pk) => pk.as_ref(),
            V818::ClientBoundControlSchemeSetPacket(pk) => pk.as_ref(),
            V818::ClientBoundDebugRendererPacket(pk) => pk.as_ref(),
            V818::ClientBoundMapItemDataPacket(pk) => pk.as_ref(),
            V818::ClientCacheBlobStatusPacket(pk) => pk.as_ref(),
            V818::ClientCacheMissResponsePacket(pk) => pk.as_ref(),
            V818::ClientCacheStatusPacket(pk) => pk.as_ref(),
            V818::ClientToServerHandshakePacket(pk) => pk.as_ref(),
            V818::CodeBuilderPacket(pk) => pk.as_ref(),
            V818::CodeBuilderSourcePacket(pk) => pk.as_ref(),
            V818::CommandBlockUpdatePacket(pk) => pk.as_ref(),
            V818::CommandOutputPacket(pk) => pk.as_ref(),
            V818::CommandRequestPacket(pk) => pk.as_ref(),
            V818::CompletedUsingItemPacket(pk) => pk.as_ref(),
            V818::ContainerClosePacket(pk) => pk.as_ref(),
            V818::ContainerOpenPacket(pk) => pk.as_ref(),
            V818::ContainerRegistryCleanupPacket(pk) => pk.as_ref(),
            V818::ContainerSetDataPacket(pk) => pk.as_ref(),
            V818::CorrectPlayerMovePredictionPacket(pk) => pk.as_ref(),
            V818::CraftingDataPacket(pk) => pk.as_ref(),
            V818::CreatePhotoPacket(pk) => pk.as_ref(),
            V818::CreativeContentPacket(pk) => pk.as_ref(),
            V818::CurrentStructureFeaturePacket(pk) => pk.as_ref(),
            V818::DeathInfoPacket(pk) => pk.as_ref(),
            V818::DebugDrawerPacket(pk) => pk.as_ref(),
            V818::DebugInfoPacket(pk) => pk.as_ref(),
            V818::DimensionDataPacket(pk) => pk.as_ref(),
            V818::DisconnectPacket(pk) => pk.as_ref(),
            V818::EditorNetworkPacket(pk) => pk.as_ref(),
            V818::EduUriResourcePacket(pk) => pk.as_ref(),
            V818::EducationSettingsPacket(pk) => pk.as_ref(),
            V818::EmoteListPacket(pk) => pk.as_ref(),
            V818::EmotePacket(pk) => pk.as_ref(),
            V818::FeatureRegistryPacket(pk) => pk.as_ref(),
            V818::GameRulesChangedPacket(pk) => pk.as_ref(),
            V818::GameTestRequestPacket(pk) => pk.as_ref(),
            V818::GameTestResultsPacket(pk) => pk.as_ref(),
            V818::GuiDataPickItemPacket(pk) => pk.as_ref(),
            V818::HurtArmorPacket(pk) => pk.as_ref(),
            V818::InteractPacket(pk) => pk.as_ref(),
            V818::InventoryContentPacket(pk) => pk.as_ref(),
            V818::InventorySlotPacket(pk) => pk.as_ref(),
            V818::InventoryTransactionPacket(pk) => pk.as_ref(),
            V818::ItemComponentPacket(pk) => pk.as_ref(),
            V818::ItemStackRequestPacket(pk) => pk.as_ref(),
            V818::ItemStackResponsePacket(pk) => pk.as_ref(),
            V818::JigsawStructureDataPacket(pk) => pk.as_ref(),
            V818::LabTablePacket(pk) => pk.as_ref(),
            V818::LecternUpdatePacket(pk) => pk.as_ref(),
            V818::LegacyTelemetryEventPacket(pk) => pk.as_ref(),
            V818::LessonProgressPacket(pk) => pk.as_ref(),
            V818::LevelChunkPacket(pk) => pk.as_ref(),
            V818::LevelEventGenericPacket(pk) => pk.as_ref(),
            V818::LevelEventPacket(pk) => pk.as_ref(),
            V818::LevelSoundEventPacket(pk) => pk.as_ref(),
            V818::LoginPacket(pk) => pk.as_ref(),
            V818::MapCreateLockedCopyPacket(pk) => pk.as_ref(),
            V818::MapInfoRequestPacket(pk) => pk.as_ref(),
            V818::MobArmorEquipmentPacket(pk) => pk.as_ref(),
            V818::MobEffectPacket(pk) => pk.as_ref(),
            V818::MobEquipmentPacket(pk) => pk.as_ref(),
            V818::ModalFormRequestPacket(pk) => pk.as_ref(),
            V818::ModalFormResponsePacket(pk) => pk.as_ref(),
            V818::MotionPredictionHintsPacket(pk) => pk.as_ref(),
            V818::MoveActorAbsolutePacket(pk) => pk.as_ref(),
            V818::MoveActorDeltaPacket(pk) => pk.as_ref(),
            V818::MovePlayerPacket(pk) => pk.as_ref(),
            V818::MovementEffectPacket(pk) => pk.as_ref(),
            V818::MovementPredictionSyncPacket(pk) => pk.as_ref(),
            V818::MultiplayerSettingsPacket(pk) => pk.as_ref(),
            V818::NetworkChunkPublisherUpdatePacket(pk) => pk.as_ref(),
            V818::NetworkSettingsPacket(pk) => pk.as_ref(),
            V818::NetworkStackLatencyPacket(pk) => pk.as_ref(),
            V818::NpcDialoguePacket(pk) => pk.as_ref(),
            V818::NpcRequestPacket(pk) => pk.as_ref(),
            V818::OnScreenTextureAnimationPacket(pk) => pk.as_ref(),
            V818::OpenSignPacket(pk) => pk.as_ref(),
            V818::PacketViolationWarningPacket(pk) => pk.as_ref(),
            V818::PhotoTransferPacket(pk) => pk.as_ref(),
            V818::PlaySoundPacket(pk) => pk.as_ref(),
            V818::PlayStatusPacket(pk) => pk.as_ref(),
            V818::PlayerActionPacket(pk) => pk.as_ref(),
            V818::PlayerArmorDamagePacket(pk) => pk.as_ref(),
            V818::PlayerAuthInputPacket(pk) => pk.as_ref(),
            V818::PlayerEnchantOptionsPacket(pk) => pk.as_ref(),
            V818::PlayerFogPacket(pk) => pk.as_ref(),
            V818::PlayerHotbarPacket(pk) => pk.as_ref(),
            V818::PlayerListPacket(pk) => pk.as_ref(),
            V818::PlayerLocationPacket(pk) => pk.as_ref(),
            V818::PlayerSkinPacket(pk) => pk.as_ref(),
            V818::PlayerStartItemCooldownPacket(pk) => pk.as_ref(),
            V818::PlayerToggleCrafterSlotRequestPacket(pk) => pk.as_ref(),
            V818::PlayerUpdateEntityOverridesPacket(pk) => pk.as_ref(),
            V818::PlayerVideoCapturePacket(pk) => pk.as_ref(),
            V818::PositionTrackingDBClientRequestPacket(pk) => pk.as_ref(),
            V818::PositionTrackingDBServerBroadcastPacket(pk) => pk.as_ref(),
            V818::PurchaseReceiptPacket(pk) => pk.as_ref(),
            V818::RefreshEntitlementsPacket(pk) => pk.as_ref(),
            V818::RemoveActorPacket(pk) => pk.as_ref(),
            V818::RemoveObjectivePacket(pk) => pk.as_ref(),
            V818::RemoveVolumeEntityPacket(pk) => pk.as_ref(),
            V818::RequestAbilityPacket(pk) => pk.as_ref(),
            V818::RequestChunkRadiusPacket(pk) => pk.as_ref(),
            V818::RequestNetworkSettingsPacket(pk) => pk.as_ref(),
            V818::RequestPermissionsPacket(pk) => pk.as_ref(),
            V818::ResourcePackChunkDataPacket(pk) => pk.as_ref(),
            V818::ResourcePackChunkRequestPacket(pk) => pk.as_ref(),
            V818::ResourcePackClientResponsePacket(pk) => pk.as_ref(),
            V818::ResourcePackDataInfoPacket(pk) => pk.as_ref(),
            V818::ResourcePackStackPacket(pk) => pk.as_ref(),
            V818::ResourcePacksInfoPacket(pk) => pk.as_ref(),
            V818::RespawnPacket(pk) => pk.as_ref(),
            V818::ScriptMessagePacket(pk) => pk.as_ref(),
            V818::ServerBoundDiagnosticsPacket(pk) => pk.as_ref(),
            V818::ServerBoundLoadingScreenPacket(pk) => pk.as_ref(),
            V818::ServerPlayerPostMovePositionPacket(pk) => pk.as_ref(),
            V818::ServerSettingsRequestPacket(pk) => pk.as_ref(),
            V818::ServerSettingsResponsePacket(pk) => pk.as_ref(),
            V818::ServerStatsPacket(pk) => pk.as_ref(),
            V818::ServerToClientHandshakePacket(pk) => pk.as_ref(),
            V818::SetActorDataPacket(pk) => pk.as_ref(),
            V818::SetActorLinkPacket(pk) => pk.as_ref(),
            V818::SetActorMotionPacket(pk) => pk.as_ref(),
            V818::SetCommandsEnabledPacket(pk) => pk.as_ref(),
            V818::SetDefaultGameTypePacket(pk) => pk.as_ref(),
            V818::SetDifficultyPacket(pk) => pk.as_ref(),
            V818::SetDisplayObjectivePacket(pk) => pk.as_ref(),
            V818::SetHealthPacket(pk) => pk.as_ref(),
            V818::SetHudPacket(pk) => pk.as_ref(),
            V818::SetLastHurtByPacket(pk) => pk.as_ref(),
            V818::SetLocalPlayerAsInitializedPacket(pk) => pk.as_ref(),
            V818::SetPlayerGameTypePacket(pk) => pk.as_ref(),
            V818::SetPlayerInventoryOptionsPacket(pk) => pk.as_ref(),
            V818::SetScorePacket(pk) => pk.as_ref(),
            V818::SetScoreboardIdentityPacket(pk) => pk.as_ref(),
            V818::SetSpawnPositionPacket(pk) => pk.as_ref(),
            V818::SetTimePacket(pk) => pk.as_ref(),
            V818::SetTitlePacket(pk) => pk.as_ref(),
            V818::SettingsCommandPacket(pk) => pk.as_ref(),
            V818::ShowCreditsPacket(pk) => pk.as_ref(),
            V818::ShowProfilePacket(pk) => pk.as_ref(),
            V818::ShowStoreOfferPacket(pk) => pk.as_ref(),
            V818::SimpleEventPacket(pk) => pk.as_ref(),
            V818::SimulationTypePacket(pk) => pk.as_ref(),
            V818::SpawnExperienceOrbPacket(pk) => pk.as_ref(),
            V818::SpawnParticleEffectPacket(pk) => pk.as_ref(),
            V818::StartGamePacket(pk) => pk.as_ref(),
            V818::StopSoundPacket(pk) => pk.as_ref(),
            V818::StructureBlockUpdatePacket(pk) => pk.as_ref(),
            V818::StructureDataRequestPacket(pk) => pk.as_ref(),
            V818::StructureDataResponsePacket(pk) => pk.as_ref(),
            V818::SubChunkPacket(pk) => pk.as_ref(),
            V818::SubChunkRequestPacket(pk) => pk.as_ref(),
            V818::SubClientLoginPacket(pk) => pk.as_ref(),
            V818::SyncActorPropertyPacket(pk) => pk.as_ref(),
            V818::TakeItemActorPacket(pk) => pk.as_ref(),
            V818::TextPacket(pk) => pk.as_ref(),
            V818::TickingAreaLoadStatusPacket(pk) => pk.as_ref(),
            V818::ToastRequestPacket(pk) => pk.as_ref(),
            V818::TransferPlayerPacket(pk) => pk.as_ref(),
            V818::TrimDataPacket(pk) => pk.as_ref(),
            V818::UnlockedRecipesPacket(pk) => pk.as_ref(),
            V818::UpdateAbilitiesPacket(pk) => pk.as_ref(),
            V818::UpdateAdventureSettingsPacket(pk) => pk.as_ref(),
            V818::UpdateAttributesPacket(pk) => pk.as_ref(),
            V818::UpdateBlockPacket(pk) => pk.as_ref(),
            V818::UpdateBlockSyncedPacket(pk) => pk.as_ref(),
            V818::UpdateClientInputLocksPacket(pk) => pk.as_ref(),
            V818::UpdateClientOptionsPacket(pk) => pk.as_ref(),
            V818::UpdateEquipPacket(pk) => pk.as_ref(),
            V818::UpdatePlayerGameTypePacket(pk) => pk.as_ref(),
            V818::UpdateSoftEnumPacket(pk) => pk.as_ref(),
            V818::UpdateSubChunkBlocksPacket(pk) => pk.as_ref(),
            V818::UpdateTradePacket(pk) => pk.as_ref(),
            V818::Unknown(pk) => pk.as_ref(),
        }
    }
}
#[cfg(feature = "packet-dyn")]
impl From<V818> for Box<dyn nexus_protocol_codec::PacketDyn> {
    fn from(val: V818) -> Box<dyn nexus_protocol_codec::PacketDyn> {
        match val {
            V818::ActorEventPacket(pk) => pk,
            V818::ActorPickRequestPacket(pk) => pk,
            V818::AddActorPacket(pk) => pk,
            V818::AddBehaviourTreePacket(pk) => pk,
            V818::AddItemActorPacket(pk) => pk,
            V818::AddPaintingPacket(pk) => pk,
            V818::AddPlayerPacket(pk) => pk,
            V818::AddVolumeEntityPacket(pk) => pk,
            V818::AgentActionEventPacket(pk) => pk,
            V818::AgentAnimationPacket(pk) => pk,
            V818::AnimateEntityPacket(pk) => pk,
            V818::AnimatePacket(pk) => pk,
            V818::AnvilDamagePacket(pk) => pk,
            V818::AutomationClientConnectPacket(pk) => pk,
            V818::AvailableActorIdentifiersPacket(pk) => pk,
            V818::AvailableCommandsPacket(pk) => pk,
            V818::AwardAchievementPacket(pk) => pk,
            V818::BiomeDefinitionListPacket(pk) => pk,
            V818::BlockActorDataPacket(pk) => pk,
            V818::BlockEventPacket(pk) => pk,
            V818::BlockPickRequestPacket(pk) => pk,
            V818::BookEditPacket(pk) => pk,
            V818::BossEventPacket(pk) => pk,
            V818::CameraAimAssistInstructionPacket(pk) => pk,
            V818::CameraAimAssistPacket(pk) => pk,
            V818::CameraAimAssistPresetsPacket(pk) => pk,
            V818::CameraInstructionPacket(pk) => pk,
            V818::CameraPacket(pk) => pk,
            V818::CameraPresetsPacket(pk) => pk,
            V818::CameraShakePacket(pk) => pk,
            V818::ChangeDimensionPacket(pk) => pk,
            V818::ChangeMobPropertyPacket(pk) => pk,
            V818::ChunkRadiusUpdatedPacket(pk) => pk,
            V818::ClientBoundCloseFormPacket(pk) => pk,
            V818::ClientBoundControlSchemeSetPacket(pk) => pk,
            V818::ClientBoundDebugRendererPacket(pk) => pk,
            V818::ClientBoundMapItemDataPacket(pk) => pk,
            V818::ClientCacheBlobStatusPacket(pk) => pk,
            V818::ClientCacheMissResponsePacket(pk) => pk,
            V818::ClientCacheStatusPacket(pk) => pk,
            V818::ClientToServerHandshakePacket(pk) => pk,
            V818::CodeBuilderPacket(pk) => pk,
            V818::CodeBuilderSourcePacket(pk) => pk,
            V818::CommandBlockUpdatePacket(pk) => pk,
            V818::CommandOutputPacket(pk) => pk,
            V818::CommandRequestPacket(pk) => pk,
            V818::CompletedUsingItemPacket(pk) => pk,
            V818::ContainerClosePacket(pk) => pk,
            V818::ContainerOpenPacket(pk) => pk,
            V818::ContainerRegistryCleanupPacket(pk) => pk,
            V818::ContainerSetDataPacket(pk) => pk,
            V818::CorrectPlayerMovePredictionPacket(pk) => pk,
            V818::CraftingDataPacket(pk) => pk,
            V818::CreatePhotoPacket(pk) => pk,
            V818::CreativeContentPacket(pk) => pk,
            V818::CurrentStructureFeaturePacket(pk) => pk,
            V818::DeathInfoPacket(pk) => pk,
            V818::DebugDrawerPacket(pk) => pk,
            V818::DebugInfoPacket(pk) => pk,
            V818::DimensionDataPacket(pk) => pk,
            V818::DisconnectPacket(pk) => pk,
            V818::EditorNetworkPacket(pk) => pk,
            V818::EduUriResourcePacket(pk) => pk,
            V818::EducationSettingsPacket(pk) => pk,
            V818::EmoteListPacket(pk) => pk,
            V818::EmotePacket(pk) => pk,
            V818::FeatureRegistryPacket(pk) => pk,
            V818::GameRulesChangedPacket(pk) => pk,
            V818::GameTestRequestPacket(pk) => pk,
            V818::GameTestResultsPacket(pk) => pk,
            V818::GuiDataPickItemPacket(pk) => pk,
            V818::HurtArmorPacket(pk) => pk,
            V818::InteractPacket(pk) => pk,
            V818::InventoryContentPacket(pk) => pk,
            V818::InventorySlotPacket(pk) => pk,
            V818::InventoryTransactionPacket(pk) => pk,
            V818::ItemComponentPacket(pk) => pk,
            V818::ItemStackRequestPacket(pk) => pk,
            V818::ItemStackResponsePacket(pk) => pk,
            V818::JigsawStructureDataPacket(pk) => pk,
            V818::LabTablePacket(pk) => pk,
            V818::LecternUpdatePacket(pk) => pk,
            V818::LegacyTelemetryEventPacket(pk) => pk,
            V818::LessonProgressPacket(pk) => pk,
            V818::LevelChunkPacket(pk) => pk,
            V818::LevelEventGenericPacket(pk) => pk,
            V818::LevelEventPacket(pk) => pk,
            V818::LevelSoundEventPacket(pk) => pk,
            V818::LoginPacket(pk) => pk,
            V818::MapCreateLockedCopyPacket(pk) => pk,
            V818::MapInfoRequestPacket(pk) => pk,
            V818::MobArmorEquipmentPacket(pk) => pk,
            V818::MobEffectPacket(pk) => pk,
            V818::MobEquipmentPacket(pk) => pk,
            V818::ModalFormRequestPacket(pk) => pk,
            V818::ModalFormResponsePacket(pk) => pk,
            V818::MotionPredictionHintsPacket(pk) => pk,
            V818::MoveActorAbsolutePacket(pk) => pk,
            V818::MoveActorDeltaPacket(pk) => pk,
            V818::MovePlayerPacket(pk) => pk,
            V818::MovementEffectPacket(pk) => pk,
            V818::MovementPredictionSyncPacket(pk) => pk,
            V818::MultiplayerSettingsPacket(pk) => pk,
            V818::NetworkChunkPublisherUpdatePacket(pk) => pk,
            V818::NetworkSettingsPacket(pk) => pk,
            V818::NetworkStackLatencyPacket(pk) => pk,
            V818::NpcDialoguePacket(pk) => pk,
            V818::NpcRequestPacket(pk) => pk,
            V818::OnScreenTextureAnimationPacket(pk) => pk,
            V818::OpenSignPacket(pk) => pk,
            V818::PacketViolationWarningPacket(pk) => pk,
            V818::PhotoTransferPacket(pk) => pk,
            V818::PlaySoundPacket(pk) => pk,
            V818::PlayStatusPacket(pk) => pk,
            V818::PlayerActionPacket(pk) => pk,
            V818::PlayerArmorDamagePacket(pk) => pk,
            V818::PlayerAuthInputPacket(pk) => pk,
            V818::PlayerEnchantOptionsPacket(pk) => pk,
            V818::PlayerFogPacket(pk) => pk,
            V818::PlayerHotbarPacket(pk) => pk,
            V818::PlayerListPacket(pk) => pk,
            V818::PlayerLocationPacket(pk) => pk,
            V818::PlayerSkinPacket(pk) => pk,
            V818::PlayerStartItemCooldownPacket(pk) => pk,
            V818::PlayerToggleCrafterSlotRequestPacket(pk) => pk,
            V818::PlayerUpdateEntityOverridesPacket(pk) => pk,
            V818::PlayerVideoCapturePacket(pk) => pk,
            V818::PositionTrackingDBClientRequestPacket(pk) => pk,
            V818::PositionTrackingDBServerBroadcastPacket(pk) => pk,
            V818::PurchaseReceiptPacket(pk) => pk,
            V818::RefreshEntitlementsPacket(pk) => pk,
            V818::RemoveActorPacket(pk) => pk,
            V818::RemoveObjectivePacket(pk) => pk,
            V818::RemoveVolumeEntityPacket(pk) => pk,
            V818::RequestAbilityPacket(pk) => pk,
            V818::RequestChunkRadiusPacket(pk) => pk,
            V818::RequestNetworkSettingsPacket(pk) => pk,
            V818::RequestPermissionsPacket(pk) => pk,
            V818::ResourcePackChunkDataPacket(pk) => pk,
            V818::ResourcePackChunkRequestPacket(pk) => pk,
            V818::ResourcePackClientResponsePacket(pk) => pk,
            V818::ResourcePackDataInfoPacket(pk) => pk,
            V818::ResourcePackStackPacket(pk) => pk,
            V818::ResourcePacksInfoPacket(pk) => pk,
            V818::RespawnPacket(pk) => pk,
            V818::ScriptMessagePacket(pk) => pk,
            V818::ServerBoundDiagnosticsPacket(pk) => pk,
            V818::ServerBoundLoadingScreenPacket(pk) => pk,
            V818::ServerPlayerPostMovePositionPacket(pk) => pk,
            V818::ServerSettingsRequestPacket(pk) => pk,
            V818::ServerSettingsResponsePacket(pk) => pk,
            V818::ServerStatsPacket(pk) => pk,
            V818::ServerToClientHandshakePacket(pk) => pk,
            V818::SetActorDataPacket(pk) => pk,
            V818::SetActorLinkPacket(pk) => pk,
            V818::SetActorMotionPacket(pk) => pk,
            V818::SetCommandsEnabledPacket(pk) => pk,
            V818::SetDefaultGameTypePacket(pk) => pk,
            V818::SetDifficultyPacket(pk) => pk,
            V818::SetDisplayObjectivePacket(pk) => pk,
            V818::SetHealthPacket(pk) => pk,
            V818::SetHudPacket(pk) => pk,
            V818::SetLastHurtByPacket(pk) => pk,
            V818::SetLocalPlayerAsInitializedPacket(pk) => pk,
            V818::SetPlayerGameTypePacket(pk) => pk,
            V818::SetPlayerInventoryOptionsPacket(pk) => pk,
            V818::SetScorePacket(pk) => pk,
            V818::SetScoreboardIdentityPacket(pk) => pk,
            V818::SetSpawnPositionPacket(pk) => pk,
            V818::SetTimePacket(pk) => pk,
            V818::SetTitlePacket(pk) => pk,
            V818::SettingsCommandPacket(pk) => pk,
            V818::ShowCreditsPacket(pk) => pk,
            V818::ShowProfilePacket(pk) => pk,
            V818::ShowStoreOfferPacket(pk) => pk,
            V818::SimpleEventPacket(pk) => pk,
            V818::SimulationTypePacket(pk) => pk,
            V818::SpawnExperienceOrbPacket(pk) => pk,
            V818::SpawnParticleEffectPacket(pk) => pk,
            V818::StartGamePacket(pk) => pk,
            V818::StopSoundPacket(pk) => pk,
            V818::StructureBlockUpdatePacket(pk) => pk,
            V818::StructureDataRequestPacket(pk) => pk,
            V818::StructureDataResponsePacket(pk) => pk,
            V818::SubChunkPacket(pk) => pk,
            V818::SubChunkRequestPacket(pk) => pk,
            V818::SubClientLoginPacket(pk) => pk,
            V818::SyncActorPropertyPacket(pk) => pk,
            V818::TakeItemActorPacket(pk) => pk,
            V818::TextPacket(pk) => pk,
            V818::TickingAreaLoadStatusPacket(pk) => pk,
            V818::ToastRequestPacket(pk) => pk,
            V818::TransferPlayerPacket(pk) => pk,
            V818::TrimDataPacket(pk) => pk,
            V818::UnlockedRecipesPacket(pk) => pk,
            V818::UpdateAbilitiesPacket(pk) => pk,
            V818::UpdateAdventureSettingsPacket(pk) => pk,
            V818::UpdateAttributesPacket(pk) => pk,
            V818::UpdateBlockPacket(pk) => pk,
            V818::UpdateBlockSyncedPacket(pk) => pk,
            V818::UpdateClientInputLocksPacket(pk) => pk,
            V818::UpdateClientOptionsPacket(pk) => pk,
            V818::UpdateEquipPacket(pk) => pk,
            V818::UpdatePlayerGameTypePacket(pk) => pk,
            V818::UpdateSoftEnumPacket(pk) => pk,
            V818::UpdateSubChunkBlocksPacket(pk) => pk,
            V818::UpdateTradePacket(pk) => pk,
            V818::Unknown(pk) => pk,
        }
    }
}
