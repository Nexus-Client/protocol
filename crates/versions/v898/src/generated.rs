#![allow(unused, clippy::too_many_lines)]
use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_traits::ProtoVersionEnums;
use nexus_protocol_traits::ProtoVersionPackets;
use nexus_protocol_traits::ProtoVersionTypes;
#[derive(Clone, std::fmt::Debug)]
pub enum V898 {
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
    ClientBoundDataStorePacket(Box<<Self as ProtoVersionPackets>::ClientBoundDataStorePacket>),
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
    GraphicsParameterOverridePacket(
        Box<<Self as ProtoVersionPackets>::GraphicsParameterOverridePacket>,
    ),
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
    ServerBoundDataStorePacket(Box<<Self as ProtoVersionPackets>::ServerBoundDataStorePacket>),
    ServerBoundDiagnosticsPacket(Box<<Self as ProtoVersionPackets>::ServerBoundDiagnosticsPacket>),
    ServerBoundLoadingScreenPacket(
        Box<<Self as ProtoVersionPackets>::ServerBoundLoadingScreenPacket>,
    ),
    ServerBoundPackSettingChangePacket(
        Box<<Self as ProtoVersionPackets>::ServerBoundPackSettingChangePacket>,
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
impl nexus_protocol_codec::Packets for V898 {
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
            V898::ActorEventPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ActorPickRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorPickRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AddActorPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddActorPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AddBehaviourTreePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddBehaviourTreePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AddItemActorPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddItemActorPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AddPaintingPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPaintingPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AddPlayerPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPlayerPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AddVolumeEntityPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddVolumeEntityPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AgentActionEventPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentActionEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AgentAnimationPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentAnimationPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AnimateEntityPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimateEntityPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AnimatePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimatePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AnvilDamagePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnvilDamagePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AutomationClientConnectPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AutomationClientConnectPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AvailableActorIdentifiersPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableActorIdentifiersPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AvailableCommandsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableCommandsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::AwardAchievementPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AwardAchievementPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::BiomeDefinitionListPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BiomeDefinitionListPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::BlockActorDataPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockActorDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::BlockEventPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::BlockPickRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockPickRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::BookEditPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BookEditPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::BossEventPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BossEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CameraAimAssistInstructionPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistInstructionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CameraAimAssistPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CameraAimAssistPresetsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPresetsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CameraInstructionPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraInstructionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CameraPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CameraPresetsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPresetsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CameraShakePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraShakePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ChangeDimensionPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeDimensionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ChangeMobPropertyPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeMobPropertyPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ChunkRadiusUpdatedPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChunkRadiusUpdatedPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ClientBoundCloseFormPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundCloseFormPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ClientBoundControlSchemeSetPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundControlSchemeSetPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ClientBoundDataStorePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDataStorePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ClientBoundDebugRendererPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDebugRendererPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ClientBoundMapItemDataPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundMapItemDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ClientCacheBlobStatusPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheBlobStatusPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ClientCacheMissResponsePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheMissResponsePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ClientCacheStatusPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheStatusPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ClientToServerHandshakePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientToServerHandshakePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CodeBuilderPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CodeBuilderSourcePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderSourcePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CommandBlockUpdatePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandBlockUpdatePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CommandOutputPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandOutputPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CommandRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CompletedUsingItemPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CompletedUsingItemPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ContainerClosePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerClosePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ContainerOpenPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerOpenPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ContainerRegistryCleanupPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerRegistryCleanupPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ContainerSetDataPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerSetDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CorrectPlayerMovePredictionPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CorrectPlayerMovePredictionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CraftingDataPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CraftingDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CreatePhotoPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreatePhotoPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CreativeContentPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreativeContentPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::CurrentStructureFeaturePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CurrentStructureFeaturePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::DeathInfoPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DeathInfoPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::DebugDrawerPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugDrawerPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::DebugInfoPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugInfoPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::DimensionDataPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DimensionDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::DisconnectPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DisconnectPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::EditorNetworkPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EditorNetworkPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::EduUriResourcePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EduUriResourcePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::EducationSettingsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EducationSettingsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::EmoteListPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmoteListPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::EmotePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmotePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::FeatureRegistryPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(FeatureRegistryPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::GameRulesChangedPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameRulesChangedPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::GameTestRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::GameTestResultsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestResultsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::GraphicsParameterOverridePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GraphicsParameterOverridePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::GuiDataPickItemPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GuiDataPickItemPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::HurtArmorPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(HurtArmorPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::InteractPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InteractPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::InventoryContentPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryContentPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::InventorySlotPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventorySlotPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::InventoryTransactionPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryTransactionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ItemComponentPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemComponentPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ItemStackRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ItemStackResponsePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackResponsePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::JigsawStructureDataPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(JigsawStructureDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::LabTablePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LabTablePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::LecternUpdatePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LecternUpdatePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::LegacyTelemetryEventPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LegacyTelemetryEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::LessonProgressPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LessonProgressPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::LevelChunkPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelChunkPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::LevelEventGenericPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventGenericPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::LevelEventPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::LevelSoundEventPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::LoginPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LoginPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::MapCreateLockedCopyPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapCreateLockedCopyPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::MapInfoRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapInfoRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::MobArmorEquipmentPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobArmorEquipmentPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::MobEffectPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEffectPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::MobEquipmentPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEquipmentPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ModalFormRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ModalFormResponsePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormResponsePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::MotionPredictionHintsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MotionPredictionHintsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::MoveActorAbsolutePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorAbsolutePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::MoveActorDeltaPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorDeltaPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::MovePlayerPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovePlayerPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::MovementEffectPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementEffectPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::MovementPredictionSyncPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementPredictionSyncPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::MultiplayerSettingsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MultiplayerSettingsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::NetworkChunkPublisherUpdatePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkChunkPublisherUpdatePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::NetworkSettingsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkSettingsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::NetworkStackLatencyPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkStackLatencyPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::NpcDialoguePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcDialoguePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::NpcRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::OnScreenTextureAnimationPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OnScreenTextureAnimationPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::OpenSignPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OpenSignPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PacketViolationWarningPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PacketViolationWarningPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PhotoTransferPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PhotoTransferPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlaySoundPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlaySoundPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayStatusPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayStatusPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerActionPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerActionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerArmorDamagePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerArmorDamagePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerAuthInputPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerAuthInputPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerEnchantOptionsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerEnchantOptionsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerFogPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerFogPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerHotbarPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerHotbarPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerListPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerListPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerLocationPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerLocationPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerSkinPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerSkinPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerStartItemCooldownPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerStartItemCooldownPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerToggleCrafterSlotRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PlayerToggleCrafterSlotRequestPacket
                            ),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerUpdateEntityOverridesPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerUpdateEntityOverridesPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PlayerVideoCapturePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerVideoCapturePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PositionTrackingDBClientRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBClientRequestPacket
                            ),
                            packet_id: <<V898 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PositionTrackingDBServerBroadcastPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBServerBroadcastPacket
                            ),
                            packet_id: <<V898 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::PurchaseReceiptPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PurchaseReceiptPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::RefreshEntitlementsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RefreshEntitlementsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::RemoveActorPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveActorPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::RemoveObjectivePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveObjectivePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::RemoveVolumeEntityPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveVolumeEntityPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::RequestAbilityPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestAbilityPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::RequestChunkRadiusPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestChunkRadiusPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::RequestNetworkSettingsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestNetworkSettingsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::RequestPermissionsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestPermissionsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ResourcePackChunkDataPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ResourcePackChunkRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ResourcePackClientResponsePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackClientResponsePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ResourcePackDataInfoPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackDataInfoPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ResourcePackStackPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackStackPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ResourcePacksInfoPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePacksInfoPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::RespawnPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RespawnPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ScriptMessagePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ScriptMessagePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ServerBoundDataStorePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDataStorePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ServerBoundDiagnosticsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDiagnosticsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ServerBoundLoadingScreenPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundLoadingScreenPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ServerBoundPackSettingChangePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundPackSettingChangePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ServerPlayerPostMovePositionPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPlayerPostMovePositionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ServerSettingsRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ServerSettingsResponsePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsResponsePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ServerStatsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStatsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ServerToClientHandshakePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerToClientHandshakePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetActorDataPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetActorLinkPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorLinkPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetActorMotionPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorMotionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetCommandsEnabledPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetCommandsEnabledPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetDefaultGameTypePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDefaultGameTypePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetDifficultyPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDifficultyPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetDisplayObjectivePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDisplayObjectivePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetHealthPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHealthPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetHudPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHudPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetLastHurtByPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLastHurtByPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetLocalPlayerAsInitializedPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLocalPlayerAsInitializedPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetPlayerGameTypePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerGameTypePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetPlayerInventoryOptionsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerInventoryOptionsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetScorePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScorePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetScoreboardIdentityPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScoreboardIdentityPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetSpawnPositionPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetSpawnPositionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetTimePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTimePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SetTitlePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTitlePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SettingsCommandPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SettingsCommandPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ShowCreditsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowCreditsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ShowProfilePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowProfilePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ShowStoreOfferPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowStoreOfferPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SimpleEventPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimpleEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SimulationTypePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimulationTypePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SpawnExperienceOrbPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnExperienceOrbPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SpawnParticleEffectPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnParticleEffectPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::StartGamePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StartGamePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::StopSoundPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StopSoundPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::StructureBlockUpdatePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureBlockUpdatePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::StructureDataRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::StructureDataResponsePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataResponsePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SubChunkPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SubChunkRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SubClientLoginPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubClientLoginPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::SyncActorPropertyPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncActorPropertyPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::TakeItemActorPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TakeItemActorPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::TextPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TextPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::TickingAreaLoadStatusPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TickingAreaLoadStatusPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::ToastRequestPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ToastRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::TransferPlayerPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TransferPlayerPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::TrimDataPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TrimDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UnlockedRecipesPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UnlockedRecipesPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UpdateAbilitiesPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAbilitiesPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UpdateAdventureSettingsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAdventureSettingsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UpdateAttributesPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAttributesPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UpdateBlockPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UpdateBlockSyncedPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockSyncedPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UpdateClientInputLocksPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientInputLocksPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UpdateClientOptionsPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientOptionsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UpdateEquipPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateEquipPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UpdatePlayerGameTypePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdatePlayerGameTypePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UpdateSoftEnumPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSoftEnumPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UpdateSubChunkBlocksPacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSubChunkBlocksPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::UpdateTradePacket(pk) => {
                match <<V898 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateTradePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V898::Unknown(pk) => {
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
            <<V898 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ActorEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ActorPickRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorPickRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AddActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddActorPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AddBehaviourTreePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddBehaviourTreePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AddItemActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddItemActorPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AddPaintingPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPaintingPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AddPlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPlayerPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AddVolumeEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddVolumeEntityPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AgentActionEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentActionEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AgentAnimationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentAnimationPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AnimateEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimateEntityPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AnimatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimatePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AnvilDamagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnvilDamagePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AutomationClientConnectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AutomationClientConnectPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AvailableActorIdentifiersPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableActorIdentifiersPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AvailableCommandsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableCommandsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::AwardAchievementPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AwardAchievementPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::BiomeDefinitionListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BiomeDefinitionListPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::BlockActorDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockActorDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::BlockEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::BlockPickRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockPickRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::BookEditPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BookEditPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::BossEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BossEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CameraAimAssistInstructionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistInstructionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CameraAimAssistPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CameraAimAssistPresetsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPresetsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CameraInstructionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraInstructionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CameraPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CameraPresetsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPresetsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CameraShakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraShakePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ChangeDimensionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeDimensionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ChangeMobPropertyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeMobPropertyPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ChunkRadiusUpdatedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChunkRadiusUpdatedPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ClientBoundCloseFormPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundCloseFormPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ClientBoundControlSchemeSetPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundControlSchemeSetPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ClientBoundDataStorePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDataStorePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ClientBoundDebugRendererPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDebugRendererPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ClientBoundMapItemDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundMapItemDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ClientCacheBlobStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheBlobStatusPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ClientCacheMissResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheMissResponsePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ClientCacheStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheStatusPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ClientToServerHandshakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientToServerHandshakePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CodeBuilderPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CodeBuilderSourcePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderSourcePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CommandBlockUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandBlockUpdatePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CommandOutputPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandOutputPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CommandRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CompletedUsingItemPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CompletedUsingItemPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ContainerClosePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerClosePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ContainerOpenPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerOpenPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ContainerRegistryCleanupPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerRegistryCleanupPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ContainerSetDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerSetDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CorrectPlayerMovePredictionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CorrectPlayerMovePredictionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CraftingDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CraftingDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CreatePhotoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreatePhotoPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CreativeContentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreativeContentPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::CurrentStructureFeaturePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CurrentStructureFeaturePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::DeathInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DeathInfoPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::DebugDrawerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugDrawerPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::DebugInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugInfoPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::DimensionDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DimensionDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::DisconnectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DisconnectPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::EditorNetworkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EditorNetworkPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::EduUriResourcePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EduUriResourcePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::EducationSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EducationSettingsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::EmoteListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmoteListPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::EmotePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmotePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::FeatureRegistryPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(FeatureRegistryPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::GameRulesChangedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameRulesChangedPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::GameTestRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::GameTestResultsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestResultsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::GraphicsParameterOverridePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GraphicsParameterOverridePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::GuiDataPickItemPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GuiDataPickItemPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::HurtArmorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(HurtArmorPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::InteractPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InteractPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::InventoryContentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryContentPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::InventorySlotPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventorySlotPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::InventoryTransactionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryTransactionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ItemComponentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemComponentPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ItemStackRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ItemStackResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackResponsePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::JigsawStructureDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(JigsawStructureDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::LabTablePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LabTablePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::LecternUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LecternUpdatePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::LegacyTelemetryEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LegacyTelemetryEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::LessonProgressPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LessonProgressPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::LevelChunkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelChunkPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::LevelEventGenericPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventGenericPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::LevelEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::LevelSoundEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::LoginPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LoginPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::MapCreateLockedCopyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapCreateLockedCopyPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::MapInfoRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapInfoRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::MobArmorEquipmentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobArmorEquipmentPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::MobEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEffectPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::MobEquipmentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEquipmentPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ModalFormRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ModalFormResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormResponsePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::MotionPredictionHintsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MotionPredictionHintsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::MoveActorAbsolutePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorAbsolutePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::MoveActorDeltaPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorDeltaPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::MovePlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovePlayerPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::MovementEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementEffectPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::MovementPredictionSyncPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementPredictionSyncPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::MultiplayerSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MultiplayerSettingsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::NetworkChunkPublisherUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkChunkPublisherUpdatePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::NetworkSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkSettingsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::NetworkStackLatencyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkStackLatencyPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::NpcDialoguePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcDialoguePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::NpcRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::OnScreenTextureAnimationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OnScreenTextureAnimationPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::OpenSignPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OpenSignPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PacketViolationWarningPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PacketViolationWarningPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PhotoTransferPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PhotoTransferPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlaySoundPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlaySoundPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayStatusPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerActionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerActionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerArmorDamagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerArmorDamagePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerAuthInputPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerAuthInputPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerEnchantOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerEnchantOptionsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerFogPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerFogPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerHotbarPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerHotbarPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerListPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerLocationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerLocationPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerSkinPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerSkinPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerStartItemCooldownPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerStartItemCooldownPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerToggleCrafterSlotRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PlayerToggleCrafterSlotRequestPacket
                            ),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerUpdateEntityOverridesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerUpdateEntityOverridesPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PlayerVideoCapturePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerVideoCapturePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PositionTrackingDBClientRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBClientRequestPacket
                            ),
                            packet_id: <<V898 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PositionTrackingDBServerBroadcastPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBServerBroadcastPacket
                            ),
                            packet_id: <<V898 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::PurchaseReceiptPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PurchaseReceiptPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::RefreshEntitlementsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RefreshEntitlementsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::RemoveActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveActorPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::RemoveObjectivePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveObjectivePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::RemoveVolumeEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveVolumeEntityPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::RequestAbilityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestAbilityPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::RequestChunkRadiusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestChunkRadiusPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::RequestNetworkSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestNetworkSettingsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::RequestPermissionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestPermissionsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ResourcePackChunkDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ResourcePackChunkRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ResourcePackClientResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackClientResponsePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ResourcePackDataInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackDataInfoPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ResourcePackStackPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackStackPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ResourcePacksInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePacksInfoPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::RespawnPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RespawnPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ScriptMessagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ScriptMessagePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ServerBoundDataStorePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDataStorePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ServerBoundDiagnosticsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDiagnosticsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ServerBoundLoadingScreenPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundLoadingScreenPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ServerBoundPackSettingChangePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundPackSettingChangePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ServerPlayerPostMovePositionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPlayerPostMovePositionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ServerSettingsRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ServerSettingsResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsResponsePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ServerStatsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStatsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ServerToClientHandshakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerToClientHandshakePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetActorDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetActorLinkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorLinkPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetActorMotionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorMotionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetCommandsEnabledPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetCommandsEnabledPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetDefaultGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDefaultGameTypePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetDifficultyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDifficultyPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetDisplayObjectivePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDisplayObjectivePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetHealthPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHealthPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetHudPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHudPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetLastHurtByPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLastHurtByPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetLocalPlayerAsInitializedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLocalPlayerAsInitializedPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetPlayerGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerGameTypePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetPlayerInventoryOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerInventoryOptionsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetScorePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScorePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetScoreboardIdentityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScoreboardIdentityPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetSpawnPositionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetSpawnPositionPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetTimePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTimePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SetTitlePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTitlePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SettingsCommandPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SettingsCommandPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ShowCreditsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowCreditsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ShowProfilePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowProfilePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ShowStoreOfferPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowStoreOfferPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SimpleEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimpleEventPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SimulationTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimulationTypePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SpawnExperienceOrbPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnExperienceOrbPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SpawnParticleEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnParticleEffectPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::StartGamePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StartGamePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::StopSoundPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StopSoundPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::StructureBlockUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureBlockUpdatePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::StructureDataRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::StructureDataResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataResponsePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SubChunkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SubChunkRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SubClientLoginPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubClientLoginPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::SyncActorPropertyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncActorPropertyPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::TakeItemActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TakeItemActorPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::TextPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TextPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::TickingAreaLoadStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TickingAreaLoadStatusPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::ToastRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ToastRequestPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::TransferPlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TransferPlayerPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::TrimDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TrimDataPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UnlockedRecipesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UnlockedRecipesPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UpdateAbilitiesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAbilitiesPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UpdateAdventureSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAdventureSettingsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UpdateAttributesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAttributesPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UpdateBlockPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UpdateBlockSyncedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockSyncedPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UpdateClientInputLocksPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientInputLocksPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UpdateClientOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientOptionsPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UpdateEquipPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateEquipPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UpdatePlayerGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdatePlayerGameTypePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UpdateSoftEnumPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSoftEnumPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UpdateSubChunkBlocksPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSubChunkBlocksPacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V898 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V898 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V898::UpdateTradePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateTradePacket),
                            packet_id: <<V898 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID,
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
                V898::Unknown(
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
                V898::ActorEventPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ActorPickRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AddActorPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AddBehaviourTreePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AddItemActorPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AddPaintingPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AddPlayerPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AddVolumeEntityPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AgentActionEventPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AgentAnimationPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AnimateEntityPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AnimatePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AnvilDamagePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AutomationClientConnectPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AvailableActorIdentifiersPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AvailableCommandsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::AwardAchievementPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::BiomeDefinitionListPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::BlockActorDataPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::BlockEventPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::BlockPickRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::BookEditPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::BossEventPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CameraAimAssistInstructionPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CameraAimAssistPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CameraAimAssistPresetsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CameraInstructionPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CameraPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CameraPresetsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CameraShakePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ChangeDimensionPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ChangeMobPropertyPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ChunkRadiusUpdatedPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ClientBoundCloseFormPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ClientBoundControlSchemeSetPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ClientBoundDataStorePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ClientBoundDebugRendererPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ClientBoundMapItemDataPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ClientCacheBlobStatusPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ClientCacheMissResponsePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ClientCacheStatusPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ClientToServerHandshakePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CodeBuilderPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CodeBuilderSourcePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CommandBlockUpdatePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CommandOutputPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CommandRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CompletedUsingItemPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ContainerClosePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ContainerOpenPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ContainerRegistryCleanupPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ContainerSetDataPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CorrectPlayerMovePredictionPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CraftingDataPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CreatePhotoPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CreativeContentPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::CurrentStructureFeaturePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::DeathInfoPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::DebugDrawerPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::DebugInfoPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::DimensionDataPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::DisconnectPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::EditorNetworkPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::EduUriResourcePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::EducationSettingsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::EmoteListPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::EmotePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::FeatureRegistryPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::GameRulesChangedPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::GameTestRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::GameTestResultsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::GraphicsParameterOverridePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::GuiDataPickItemPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::HurtArmorPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::InteractPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::InventoryContentPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::InventorySlotPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::InventoryTransactionPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ItemComponentPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ItemStackRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ItemStackResponsePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::JigsawStructureDataPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::LabTablePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::LecternUpdatePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::LegacyTelemetryEventPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::LessonProgressPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::LevelChunkPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::LevelEventGenericPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::LevelEventPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::LevelSoundEventPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::LoginPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::MapCreateLockedCopyPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::MapInfoRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::MobArmorEquipmentPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::MobEffectPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::MobEquipmentPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ModalFormRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ModalFormResponsePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::MotionPredictionHintsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::MoveActorAbsolutePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::MoveActorDeltaPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::MovePlayerPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::MovementEffectPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::MovementPredictionSyncPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::MultiplayerSettingsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::NetworkChunkPublisherUpdatePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::NetworkSettingsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::NetworkStackLatencyPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::NpcDialoguePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::NpcRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::OnScreenTextureAnimationPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::OpenSignPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PacketViolationWarningPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PhotoTransferPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlaySoundPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayStatusPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerActionPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerArmorDamagePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerAuthInputPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerEnchantOptionsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerFogPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerHotbarPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerListPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerLocationPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerSkinPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerStartItemCooldownPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerToggleCrafterSlotRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerUpdateEntityOverridesPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PlayerVideoCapturePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PositionTrackingDBClientRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PositionTrackingDBServerBroadcastPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::PurchaseReceiptPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::RefreshEntitlementsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::RemoveActorPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::RemoveObjectivePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::RemoveVolumeEntityPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::RequestAbilityPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::RequestChunkRadiusPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::RequestNetworkSettingsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::RequestPermissionsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ResourcePackChunkDataPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ResourcePackChunkRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ResourcePackClientResponsePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ResourcePackDataInfoPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ResourcePackStackPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ResourcePacksInfoPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::RespawnPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ScriptMessagePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ServerBoundDataStorePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ServerBoundDiagnosticsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ServerBoundLoadingScreenPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ServerBoundPackSettingChangePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ServerPlayerPostMovePositionPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ServerSettingsRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ServerSettingsResponsePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ServerStatsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ServerToClientHandshakePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetActorDataPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetActorLinkPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetActorMotionPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetCommandsEnabledPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetDefaultGameTypePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetDifficultyPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetDisplayObjectivePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetHealthPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetHudPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetLastHurtByPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetLocalPlayerAsInitializedPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetPlayerGameTypePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetPlayerInventoryOptionsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetScorePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetScoreboardIdentityPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetSpawnPositionPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetTimePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SetTitlePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SettingsCommandPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ShowCreditsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ShowProfilePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ShowStoreOfferPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SimpleEventPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SimulationTypePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SpawnExperienceOrbPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SpawnParticleEffectPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::StartGamePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::StopSoundPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::StructureBlockUpdatePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::StructureDataRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::StructureDataResponsePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SubChunkPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SubChunkRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SubClientLoginPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::SyncActorPropertyPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::TakeItemActorPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::TextPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::TickingAreaLoadStatusPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::ToastRequestPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::TransferPlayerPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::TrimDataPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UnlockedRecipesPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UpdateAbilitiesPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UpdateAdventureSettingsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UpdateAttributesPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UpdateBlockPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UpdateBlockSyncedPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UpdateClientInputLocksPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UpdateClientOptionsPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UpdateEquipPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UpdatePlayerGameTypePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UpdateSoftEnumPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UpdateSubChunkBlocksPacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::UpdateTradePacket(pk) => {
                    <<V898 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V898::Unknown(pk) => pk.buf.len(),
            }
    }
    #[inline]
    fn id(&self) -> u16 {
        match self {
            V898::ActorEventPacket(_) => {
                <<V898 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ActorPickRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AddActorPacket(_) => {
                <<V898 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AddBehaviourTreePacket(_) => {
                <<V898 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AddItemActorPacket(_) => {
                <<V898 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AddPaintingPacket(_) => {
                <<V898 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AddPlayerPacket(_) => {
                <<V898 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AddVolumeEntityPacket(_) => {
                <<V898 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AgentActionEventPacket(_) => {
                <<V898 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AgentAnimationPacket(_) => {
                <<V898 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AnimateEntityPacket(_) => {
                <<V898 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AnimatePacket(_) => {
                <<V898 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AnvilDamagePacket(_) => {
                <<V898 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AutomationClientConnectPacket(_) => {
                <<V898 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AvailableActorIdentifiersPacket(_) => {
                <<V898 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AvailableCommandsPacket(_) => {
                <<V898 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::AwardAchievementPacket(_) => {
                <<V898 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::BiomeDefinitionListPacket(_) => {
                <<V898 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::BlockActorDataPacket(_) => {
                <<V898 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::BlockEventPacket(_) => {
                <<V898 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::BlockPickRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::BookEditPacket(_) => {
                <<V898 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::BossEventPacket(_) => {
                <<V898 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CameraAimAssistInstructionPacket(_) => {
                <<V898 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CameraAimAssistPacket(_) => {
                <<V898 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CameraAimAssistPresetsPacket(_) => {
                <<V898 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CameraInstructionPacket(_) => {
                <<V898 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CameraPacket(_) => {
                <<V898 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CameraPresetsPacket(_) => {
                <<V898 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CameraShakePacket(_) => {
                <<V898 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ChangeDimensionPacket(_) => {
                <<V898 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ChangeMobPropertyPacket(_) => {
                <<V898 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ChunkRadiusUpdatedPacket(_) => {
                <<V898 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ClientBoundCloseFormPacket(_) => {
                <<V898 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ClientBoundControlSchemeSetPacket(_) => {
                <<V898 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ClientBoundDataStorePacket(_) => {
                <<V898 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ClientBoundDebugRendererPacket(_) => {
                <<V898 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ClientBoundMapItemDataPacket(_) => {
                <<V898 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ClientCacheBlobStatusPacket(_) => {
                <<V898 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ClientCacheMissResponsePacket(_) => {
                <<V898 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ClientCacheStatusPacket(_) => {
                <<V898 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ClientToServerHandshakePacket(_) => {
                <<V898 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CodeBuilderPacket(_) => {
                <<V898 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CodeBuilderSourcePacket(_) => {
                <<V898 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CommandBlockUpdatePacket(_) => {
                <<V898 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CommandOutputPacket(_) => {
                <<V898 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CommandRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CompletedUsingItemPacket(_) => {
                <<V898 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ContainerClosePacket(_) => {
                <<V898 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ContainerOpenPacket(_) => {
                <<V898 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ContainerRegistryCleanupPacket(_) => {
                <<V898 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ContainerSetDataPacket(_) => {
                <<V898 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CorrectPlayerMovePredictionPacket(_) => {
                <<V898 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CraftingDataPacket(_) => {
                <<V898 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CreatePhotoPacket(_) => {
                <<V898 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CreativeContentPacket(_) => {
                <<V898 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::CurrentStructureFeaturePacket(_) => {
                <<V898 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::DeathInfoPacket(_) => {
                <<V898 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::DebugDrawerPacket(_) => {
                <<V898 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::DebugInfoPacket(_) => {
                <<V898 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::DimensionDataPacket(_) => {
                <<V898 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::DisconnectPacket(_) => {
                <<V898 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::EditorNetworkPacket(_) => {
                <<V898 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::EduUriResourcePacket(_) => {
                <<V898 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::EducationSettingsPacket(_) => {
                <<V898 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::EmoteListPacket(_) => {
                <<V898 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::EmotePacket(_) => {
                <<V898 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::FeatureRegistryPacket(_) => {
                <<V898 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::GameRulesChangedPacket(_) => {
                <<V898 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::GameTestRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::GameTestResultsPacket(_) => {
                <<V898 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::GraphicsParameterOverridePacket(_) => {
                <<V898 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::GuiDataPickItemPacket(_) => {
                <<V898 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::HurtArmorPacket(_) => {
                <<V898 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::InteractPacket(_) => {
                <<V898 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::InventoryContentPacket(_) => {
                <<V898 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::InventorySlotPacket(_) => {
                <<V898 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::InventoryTransactionPacket(_) => {
                <<V898 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ItemComponentPacket(_) => {
                <<V898 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ItemStackRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ItemStackResponsePacket(_) => {
                <<V898 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::JigsawStructureDataPacket(_) => {
                <<V898 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::LabTablePacket(_) => {
                <<V898 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::LecternUpdatePacket(_) => {
                <<V898 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::LegacyTelemetryEventPacket(_) => {
                <<V898 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::LessonProgressPacket(_) => {
                <<V898 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::LevelChunkPacket(_) => {
                <<V898 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::LevelEventGenericPacket(_) => {
                <<V898 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::LevelEventPacket(_) => {
                <<V898 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::LevelSoundEventPacket(_) => {
                <<V898 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::LoginPacket(_) => {
                <<V898 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::MapCreateLockedCopyPacket(_) => {
                <<V898 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::MapInfoRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::MobArmorEquipmentPacket(_) => {
                <<V898 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::MobEffectPacket(_) => {
                <<V898 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::MobEquipmentPacket(_) => {
                <<V898 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ModalFormRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ModalFormResponsePacket(_) => {
                <<V898 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::MotionPredictionHintsPacket(_) => {
                <<V898 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::MoveActorAbsolutePacket(_) => {
                <<V898 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::MoveActorDeltaPacket(_) => {
                <<V898 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::MovePlayerPacket(_) => {
                <<V898 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::MovementEffectPacket(_) => {
                <<V898 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::MovementPredictionSyncPacket(_) => {
                <<V898 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::MultiplayerSettingsPacket(_) => {
                <<V898 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::NetworkChunkPublisherUpdatePacket(_) => {
                <<V898 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::NetworkSettingsPacket(_) => {
                <<V898 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::NetworkStackLatencyPacket(_) => {
                <<V898 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::NpcDialoguePacket(_) => {
                <<V898 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::NpcRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::OnScreenTextureAnimationPacket(_) => {
                <<V898 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::OpenSignPacket(_) => {
                <<V898 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PacketViolationWarningPacket(_) => {
                <<V898 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PhotoTransferPacket(_) => {
                <<V898 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlaySoundPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayStatusPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerActionPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerArmorDamagePacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerAuthInputPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerEnchantOptionsPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerFogPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerHotbarPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerListPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerLocationPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerSkinPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerStartItemCooldownPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerToggleCrafterSlotRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerUpdateEntityOverridesPacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PlayerVideoCapturePacket(_) => {
                <<V898 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PositionTrackingDBClientRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PositionTrackingDBServerBroadcastPacket(_) => {
                <<V898 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::PurchaseReceiptPacket(_) => {
                <<V898 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::RefreshEntitlementsPacket(_) => {
                <<V898 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::RemoveActorPacket(_) => {
                <<V898 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::RemoveObjectivePacket(_) => {
                <<V898 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::RemoveVolumeEntityPacket(_) => {
                <<V898 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::RequestAbilityPacket(_) => {
                <<V898 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::RequestChunkRadiusPacket(_) => {
                <<V898 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::RequestNetworkSettingsPacket(_) => {
                <<V898 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::RequestPermissionsPacket(_) => {
                <<V898 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ResourcePackChunkDataPacket(_) => {
                <<V898 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ResourcePackChunkRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ResourcePackClientResponsePacket(_) => {
                <<V898 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ResourcePackDataInfoPacket(_) => {
                <<V898 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ResourcePackStackPacket(_) => {
                <<V898 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ResourcePacksInfoPacket(_) => {
                <<V898 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::RespawnPacket(_) => {
                <<V898 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ScriptMessagePacket(_) => {
                <<V898 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ServerBoundDataStorePacket(_) => {
                <<V898 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ServerBoundDiagnosticsPacket(_) => {
                <<V898 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ServerBoundLoadingScreenPacket(_) => {
                <<V898 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ServerBoundPackSettingChangePacket(_) => {
                <<V898 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ServerPlayerPostMovePositionPacket(_) => {
                <<V898 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ServerSettingsRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ServerSettingsResponsePacket(_) => {
                <<V898 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ServerStatsPacket(_) => {
                <<V898 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ServerToClientHandshakePacket(_) => {
                <<V898 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetActorDataPacket(_) => {
                <<V898 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetActorLinkPacket(_) => {
                <<V898 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetActorMotionPacket(_) => {
                <<V898 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetCommandsEnabledPacket(_) => {
                <<V898 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetDefaultGameTypePacket(_) => {
                <<V898 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetDifficultyPacket(_) => {
                <<V898 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetDisplayObjectivePacket(_) => {
                <<V898 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetHealthPacket(_) => {
                <<V898 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetHudPacket(_) => {
                <<V898 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetLastHurtByPacket(_) => {
                <<V898 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetLocalPlayerAsInitializedPacket(_) => {
                <<V898 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetPlayerGameTypePacket(_) => {
                <<V898 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetPlayerInventoryOptionsPacket(_) => {
                <<V898 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetScorePacket(_) => {
                <<V898 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetScoreboardIdentityPacket(_) => {
                <<V898 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetSpawnPositionPacket(_) => {
                <<V898 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetTimePacket(_) => {
                <<V898 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SetTitlePacket(_) => {
                <<V898 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SettingsCommandPacket(_) => {
                <<V898 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ShowCreditsPacket(_) => {
                <<V898 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ShowProfilePacket(_) => {
                <<V898 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ShowStoreOfferPacket(_) => {
                <<V898 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SimpleEventPacket(_) => {
                <<V898 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SimulationTypePacket(_) => {
                <<V898 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SpawnExperienceOrbPacket(_) => {
                <<V898 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SpawnParticleEffectPacket(_) => {
                <<V898 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::StartGamePacket(_) => {
                <<V898 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::StopSoundPacket(_) => {
                <<V898 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::StructureBlockUpdatePacket(_) => {
                <<V898 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::StructureDataRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::StructureDataResponsePacket(_) => {
                <<V898 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SubChunkPacket(_) => {
                <<V898 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SubChunkRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SubClientLoginPacket(_) => {
                <<V898 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::SyncActorPropertyPacket(_) => {
                <<V898 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::TakeItemActorPacket(_) => {
                <<V898 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::TextPacket(_) => {
                <<V898 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::TickingAreaLoadStatusPacket(_) => {
                <<V898 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::ToastRequestPacket(_) => {
                <<V898 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::TransferPlayerPacket(_) => {
                <<V898 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::TrimDataPacket(_) => {
                <<V898 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UnlockedRecipesPacket(_) => {
                <<V898 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UpdateAbilitiesPacket(_) => {
                <<V898 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UpdateAdventureSettingsPacket(_) => {
                <<V898 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UpdateAttributesPacket(_) => {
                <<V898 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UpdateBlockPacket(_) => {
                <<V898 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UpdateBlockSyncedPacket(_) => {
                <<V898 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UpdateClientInputLocksPacket(_) => {
                <<V898 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UpdateClientOptionsPacket(_) => {
                <<V898 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UpdateEquipPacket(_) => {
                <<V898 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UpdatePlayerGameTypePacket(_) => {
                <<V898 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UpdateSoftEnumPacket(_) => {
                <<V898 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UpdateSubChunkBlocksPacket(_) => {
                <<V898 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID
            }
            V898::UpdateTradePacket(_) => {
                <<V898 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID
            }
            V898::Unknown(pk) => pk.id,
        }
    }
}
impl ProtoVersionPackets for V898 {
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
    type AnimatePacket = crate::packets::AnimatePacket<Self>;
    type AnvilDamagePacket = nexus_protocol_v662::packets::AnvilDamagePacket<Self>;
    type AutomationClientConnectPacket =
        nexus_protocol_v662::packets::AutomationClientConnectPacket<Self>;
    type AvailableActorIdentifiersPacket =
        nexus_protocol_v662::packets::AvailableActorIdentifiersPacket;
    type AvailableCommandsPacket = crate::packets::AvailableCommandsPacket;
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
    type CameraAimAssistPacket = nexus_protocol_v827::packets::CameraAimAssistPacket<Self>;
    type CameraAimAssistPresetsPacket =
        nexus_protocol_v800::packets::CameraAimAssistPresetsPacket<Self>;
    type CameraInstructionPacket =
        nexus_protocol_v859::packets::CameraInstructionPacket<Self>;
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
    type ClientBoundDataStorePacket = crate::packets::ClientBoundDataStorePacket;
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
    type CommandOutputPacket = crate::packets::CommandOutputPacket<Self>;
    type CommandRequestPacket = crate::packets::CommandRequestPacket<Self>;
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
        nexus_protocol_v827::packets::CorrectPlayerMovePredictionPacket<Self>;
    type CraftingDataPacket = nexus_protocol_v662::packets::CraftingDataPacket<Self>;
    type CreatePhotoPacket = nexus_protocol_v662::packets::CreatePhotoPacket;
    type CreativeContentPacket = nexus_protocol_v776::packets::CreativeContentPacket<Self>;
    type CurrentStructureFeaturePacket =
        nexus_protocol_v712::packets::CurrentStructureFeaturePacket;
    type DeathInfoPacket = nexus_protocol_v662::packets::DeathInfoPacket;
    type DebugDrawerPacket = nexus_protocol_v818::packets::DebugDrawerPacket<Self>;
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
    type GraphicsParameterOverridePacket =
        nexus_protocol_v859::packets::GraphicsParameterOverridePacket;
    type GuiDataPickItemPacket = nexus_protocol_v662::packets::GuiDataPickItemPacket;
    type HurtArmorPacket = nexus_protocol_v662::packets::HurtArmorPacket;
    type InteractPacket = crate::packets::InteractPacket<Self>;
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
    type LegacyTelemetryEventPacket = crate::packets::LegacyTelemetryEventPacket<Self>;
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
    type MobEffectPacket = crate::packets::MobEffectPacket<Self>;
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
    type PlayerArmorDamagePacket = nexus_protocol_v844::packets::PlayerArmorDamagePacket;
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
    type ResourcePackStackPacket = crate::packets::ResourcePackStackPacket<Self>;
    type ResourcePacksInfoPacket = nexus_protocol_v818::packets::ResourcePacksInfoPacket;
    type ResourcePacksReadyForValidationPacket = ();
    type RespawnPacket = nexus_protocol_v662::packets::RespawnPacket<Self>;
    type ScriptMessagePacket = nexus_protocol_v662::packets::ScriptMessagePacket;
    type SendPartyDestinationCookiePacket = ();
    type ServerBoundCursorItemDragPacket = ();
    type ServerBoundDataDrivenClosedPacket = ();
    type ServerBoundDataStorePacket = crate::packets::ServerBoundDataStorePacket;
    type ServerBoundDiagnosticsPacket =
        nexus_protocol_v712::packets::ServerBoundDiagnosticsPacket;
    type ServerBoundLoadingScreenPacket =
        nexus_protocol_v712::packets::ServerBoundLoadingScreenPacket;
    type ServerBoundMatchmakingCancelPacket = ();
    type ServerBoundPackSettingChangePacket =
        nexus_protocol_v844::packets::ServerBoundPackSettingChangePacket;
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
    type ShowStoreOfferPacket = nexus_protocol_v859::packets::ShowStoreOfferPacket<Self>;
    type SimpleEventPacket = nexus_protocol_v662::packets::SimpleEventPacket;
    type SimulationTypePacket = nexus_protocol_v662::packets::SimulationTypePacket<Self>;
    type SpawnExperienceOrbPacket = nexus_protocol_v662::packets::SpawnExperienceOrbPacket;
    type SpawnParticleEffectPacket =
        nexus_protocol_v662::packets::SpawnParticleEffectPacket<Self>;
    type StartGamePacket = crate::packets::StartGamePacket<Self>;
    type StopSoundPacket = nexus_protocol_v712::packets::StopSoundPacket;
    type StructureBlockUpdatePacket =
        nexus_protocol_v662::packets::StructureBlockUpdatePacket<Self>;
    type StructureDataRequestPacket =
        nexus_protocol_v662::packets::StructureDataRequestPacket<Self>;
    type StructureDataResponsePacket =
        nexus_protocol_v662::packets::StructureDataResponsePacket<Self>;
    type SubChunkPacket = nexus_protocol_v818::packets::SubChunkPacket<Self>;
    type SubChunkRequestPacket = nexus_protocol_v662::packets::SubChunkRequestPacket<Self>;
    type SubClientLoginPacket = nexus_protocol_v662::packets::SubClientLoginPacket;
    type SyncActorPropertyPacket = nexus_protocol_v662::packets::SyncActorPropertyPacket;
    type SyncWorldClocksPacket = ();
    type TakeItemActorPacket = nexus_protocol_v662::packets::TakeItemActorPacket<Self>;
    type TextPacket = crate::packets::TextPacket<Self>;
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
impl ProtoVersionTypes for V898 {
    type ActorLink = nexus_protocol_v712::types::ActorLink<Self>;
    type ActorRuntimeID = nexus_protocol_v662::types::ActorRuntimeID;
    type ActorUniqueID = nexus_protocol_v662::types::ActorUniqueID;
    type AdventureSettings = nexus_protocol_v662::types::AdventureSettings;
    type BaseDescription = nexus_protocol_v662::types::BaseDescription<Self>;
    type BaseGameVersion = nexus_protocol_v662::types::BaseGameVersion;
    type BiomeCappedSurfaceData = nexus_protocol_v800::types::BiomeCappedSurfaceData;
    type BiomeClimateData = nexus_protocol_v844::types::BiomeClimateData;
    type BiomeConditionalTransformationData =
        nexus_protocol_v800::types::BiomeConditionalTransformationData<Self>;
    type BiomeConsolidatedFeatureList =
        nexus_protocol_v800::types::BiomeConsolidatedFeatureList<Self>;
    type BiomeCoordinateData = nexus_protocol_v800::types::BiomeCoordinateData;
    type BiomeDefinition = nexus_protocol_v844::types::BiomeDefinition<Self>;
    type BiomeDefinitionChunkGenData =
        nexus_protocol_v859::types::BiomeDefinitionChunkGenData<Self>;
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
    type BiomeReplacementData = nexus_protocol_v859::types::BiomeReplacementData;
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
    type CameraAimAssistCategory = crate::types::CameraAimAssistCategory<Self>;
    type CameraAimAssistItemSettings =
        nexus_protocol_v766::types::CameraAimAssistItemSettings;
    type CameraAimAssistPreset = nexus_protocol_v766::types::CameraAimAssistPreset;
    type CameraAimAssistPresetDefinition = crate::types::CameraAimAssistPresetDefinition<Self>;
    type CameraAimAssistPriority = nexus_protocol_v766::types::CameraAimAssistPriority;
    type CameraPreset = nexus_protocol_v818::types::CameraPreset<Self>;
    type CameraPresets = nexus_protocol_v662::types::CameraPresets<Self>;
    type CameraSplineInstruction = ();
    type ChunkPos = nexus_protocol_v662::types::ChunkPos;
    type Color = nexus_protocol_v800::types::Color;
    type CommandOriginData = crate::types::CommandOriginData<Self>;
    type ContainerMixDataEntry = nexus_protocol_v662::types::ContainerMixDataEntry;
    type CraftingDataEntry = nexus_protocol_v662::types::CraftingDataEntry<Self>;
    type CraftingRecipeIngredient = ();
    type DataItem = nexus_protocol_v662::types::DataItem<Self>;
    type DebugShape = nexus_protocol_v859::types::DebugShape<Self>;
    type DimensionDefinitionGroup = nexus_protocol_v662::types::DimensionDefinitionGroup;
    type EduSharedUriResource = nexus_protocol_v662::types::EduSharedUriResource;
    type EducationLevelSettings = nexus_protocol_v662::types::EducationLevelSettings;
    type EntityNetID = nexus_protocol_v662::types::EntityNetID;
    type Experiments = nexus_protocol_v662::types::Experiments;
    type FullContainerName = nexus_protocol_v729::types::FullContainerName<Self>;
    type GameRulesChangedPacketData =
        nexus_protocol_v844::types::GameRulesChangedPacketData;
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
    type LevelSettings = nexus_protocol_v844::types::LevelSettings<Self>;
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
    type SyncedPlayerMovementSettings =
        nexus_protocol_v818::types::SyncedPlayerMovementSettings;
    type WebSocketPacketData = nexus_protocol_v662::types::WebSocketPacketData;
}
impl ProtoVersionEnums for V898 {
    type AbilitiesIndex = nexus_protocol_v776::enums::AbilitiesIndex;
    type ActorBlockSyncMessageID = nexus_protocol_v662::enums::ActorBlockSyncMessageID;
    type ActorDamageCause = nexus_protocol_v662::enums::ActorDamageCause;
    type ActorDataIDs = nexus_protocol_v800::enums::ActorDataIDs;
    type ActorEvent = crate::enums::ActorEvent;
    type ActorFlags = nexus_protocol_v859::enums::ActorFlags;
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
    type CameraSplineType = nexus_protocol_v859::enums::CameraSplineType;
    type ChatRestrictionLevel = nexus_protocol_v662::enums::ChatRestrictionLevel;
    type CodeBuilderCodeStatus = nexus_protocol_v685::enums::CodeBuilderCodeStatus;
    type CodeBuilderStorageCategory =
        nexus_protocol_v662::enums::CodeBuilderStorageCategory;
    type CodeBuilderStorageOperation =
        nexus_protocol_v662::enums::CodeBuilderStorageOperation;
    type CommandBlockMode = nexus_protocol_v662::enums::CommandBlockMode;
    type CommandOriginType = crate::enums::CommandOriginType;
    type CommandOutputType = crate::enums::CommandOutputType;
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
    type ParticleType = nexus_protocol_v844::enums::ParticleType;
    type PersonaPieceType = ();
    type PhotoType = nexus_protocol_v662::enums::PhotoType;
    type PlayStatus = nexus_protocol_v662::enums::PlayStatus;
    type PlayerAuthInputData = ();
    type PlayerPermissionLevel = nexus_protocol_v662::enums::PlayerPermissionLevel;
    type PlayerPositionMode = nexus_protocol_v662::enums::PlayerPositionMode;
    type PlayerRespawnState = nexus_protocol_v662::enums::PlayerRespawnState;
    type PredictionType = nexus_protocol_v827::enums::PredictionType;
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
    type TextPacketType = crate::enums::TextPacketType;
    type TextProcessingEventOrigin = nexus_protocol_v662::enums::TextProcessingEventOrigin;
    type UIProfile = nexus_protocol_v662::enums::UIProfile;
}
impl ProtoVersion for V898 {
    const PROTOCOL_VERSION: u32 = 898u32;
    const PROTOCOL_BRANCH: &str = "r/21_u13";
    const GAME_VERSION: &str = "1.21.130";
    const RAKNET_VERSION: u8 = 11u8;
}
#[cfg(feature = "packet-dyn")]
impl AsRef<dyn nexus_protocol_codec::PacketDyn> for V898 {
    fn as_ref(&self) -> &dyn nexus_protocol_codec::PacketDyn {
        match self {
            V898::ActorEventPacket(pk) => pk.as_ref(),
            V898::ActorPickRequestPacket(pk) => pk.as_ref(),
            V898::AddActorPacket(pk) => pk.as_ref(),
            V898::AddBehaviourTreePacket(pk) => pk.as_ref(),
            V898::AddItemActorPacket(pk) => pk.as_ref(),
            V898::AddPaintingPacket(pk) => pk.as_ref(),
            V898::AddPlayerPacket(pk) => pk.as_ref(),
            V898::AddVolumeEntityPacket(pk) => pk.as_ref(),
            V898::AgentActionEventPacket(pk) => pk.as_ref(),
            V898::AgentAnimationPacket(pk) => pk.as_ref(),
            V898::AnimateEntityPacket(pk) => pk.as_ref(),
            V898::AnimatePacket(pk) => pk.as_ref(),
            V898::AnvilDamagePacket(pk) => pk.as_ref(),
            V898::AutomationClientConnectPacket(pk) => pk.as_ref(),
            V898::AvailableActorIdentifiersPacket(pk) => pk.as_ref(),
            V898::AvailableCommandsPacket(pk) => pk.as_ref(),
            V898::AwardAchievementPacket(pk) => pk.as_ref(),
            V898::BiomeDefinitionListPacket(pk) => pk.as_ref(),
            V898::BlockActorDataPacket(pk) => pk.as_ref(),
            V898::BlockEventPacket(pk) => pk.as_ref(),
            V898::BlockPickRequestPacket(pk) => pk.as_ref(),
            V898::BookEditPacket(pk) => pk.as_ref(),
            V898::BossEventPacket(pk) => pk.as_ref(),
            V898::CameraAimAssistInstructionPacket(pk) => pk.as_ref(),
            V898::CameraAimAssistPacket(pk) => pk.as_ref(),
            V898::CameraAimAssistPresetsPacket(pk) => pk.as_ref(),
            V898::CameraInstructionPacket(pk) => pk.as_ref(),
            V898::CameraPacket(pk) => pk.as_ref(),
            V898::CameraPresetsPacket(pk) => pk.as_ref(),
            V898::CameraShakePacket(pk) => pk.as_ref(),
            V898::ChangeDimensionPacket(pk) => pk.as_ref(),
            V898::ChangeMobPropertyPacket(pk) => pk.as_ref(),
            V898::ChunkRadiusUpdatedPacket(pk) => pk.as_ref(),
            V898::ClientBoundCloseFormPacket(pk) => pk.as_ref(),
            V898::ClientBoundControlSchemeSetPacket(pk) => pk.as_ref(),
            V898::ClientBoundDataStorePacket(pk) => pk.as_ref(),
            V898::ClientBoundDebugRendererPacket(pk) => pk.as_ref(),
            V898::ClientBoundMapItemDataPacket(pk) => pk.as_ref(),
            V898::ClientCacheBlobStatusPacket(pk) => pk.as_ref(),
            V898::ClientCacheMissResponsePacket(pk) => pk.as_ref(),
            V898::ClientCacheStatusPacket(pk) => pk.as_ref(),
            V898::ClientToServerHandshakePacket(pk) => pk.as_ref(),
            V898::CodeBuilderPacket(pk) => pk.as_ref(),
            V898::CodeBuilderSourcePacket(pk) => pk.as_ref(),
            V898::CommandBlockUpdatePacket(pk) => pk.as_ref(),
            V898::CommandOutputPacket(pk) => pk.as_ref(),
            V898::CommandRequestPacket(pk) => pk.as_ref(),
            V898::CompletedUsingItemPacket(pk) => pk.as_ref(),
            V898::ContainerClosePacket(pk) => pk.as_ref(),
            V898::ContainerOpenPacket(pk) => pk.as_ref(),
            V898::ContainerRegistryCleanupPacket(pk) => pk.as_ref(),
            V898::ContainerSetDataPacket(pk) => pk.as_ref(),
            V898::CorrectPlayerMovePredictionPacket(pk) => pk.as_ref(),
            V898::CraftingDataPacket(pk) => pk.as_ref(),
            V898::CreatePhotoPacket(pk) => pk.as_ref(),
            V898::CreativeContentPacket(pk) => pk.as_ref(),
            V898::CurrentStructureFeaturePacket(pk) => pk.as_ref(),
            V898::DeathInfoPacket(pk) => pk.as_ref(),
            V898::DebugDrawerPacket(pk) => pk.as_ref(),
            V898::DebugInfoPacket(pk) => pk.as_ref(),
            V898::DimensionDataPacket(pk) => pk.as_ref(),
            V898::DisconnectPacket(pk) => pk.as_ref(),
            V898::EditorNetworkPacket(pk) => pk.as_ref(),
            V898::EduUriResourcePacket(pk) => pk.as_ref(),
            V898::EducationSettingsPacket(pk) => pk.as_ref(),
            V898::EmoteListPacket(pk) => pk.as_ref(),
            V898::EmotePacket(pk) => pk.as_ref(),
            V898::FeatureRegistryPacket(pk) => pk.as_ref(),
            V898::GameRulesChangedPacket(pk) => pk.as_ref(),
            V898::GameTestRequestPacket(pk) => pk.as_ref(),
            V898::GameTestResultsPacket(pk) => pk.as_ref(),
            V898::GraphicsParameterOverridePacket(pk) => pk.as_ref(),
            V898::GuiDataPickItemPacket(pk) => pk.as_ref(),
            V898::HurtArmorPacket(pk) => pk.as_ref(),
            V898::InteractPacket(pk) => pk.as_ref(),
            V898::InventoryContentPacket(pk) => pk.as_ref(),
            V898::InventorySlotPacket(pk) => pk.as_ref(),
            V898::InventoryTransactionPacket(pk) => pk.as_ref(),
            V898::ItemComponentPacket(pk) => pk.as_ref(),
            V898::ItemStackRequestPacket(pk) => pk.as_ref(),
            V898::ItemStackResponsePacket(pk) => pk.as_ref(),
            V898::JigsawStructureDataPacket(pk) => pk.as_ref(),
            V898::LabTablePacket(pk) => pk.as_ref(),
            V898::LecternUpdatePacket(pk) => pk.as_ref(),
            V898::LegacyTelemetryEventPacket(pk) => pk.as_ref(),
            V898::LessonProgressPacket(pk) => pk.as_ref(),
            V898::LevelChunkPacket(pk) => pk.as_ref(),
            V898::LevelEventGenericPacket(pk) => pk.as_ref(),
            V898::LevelEventPacket(pk) => pk.as_ref(),
            V898::LevelSoundEventPacket(pk) => pk.as_ref(),
            V898::LoginPacket(pk) => pk.as_ref(),
            V898::MapCreateLockedCopyPacket(pk) => pk.as_ref(),
            V898::MapInfoRequestPacket(pk) => pk.as_ref(),
            V898::MobArmorEquipmentPacket(pk) => pk.as_ref(),
            V898::MobEffectPacket(pk) => pk.as_ref(),
            V898::MobEquipmentPacket(pk) => pk.as_ref(),
            V898::ModalFormRequestPacket(pk) => pk.as_ref(),
            V898::ModalFormResponsePacket(pk) => pk.as_ref(),
            V898::MotionPredictionHintsPacket(pk) => pk.as_ref(),
            V898::MoveActorAbsolutePacket(pk) => pk.as_ref(),
            V898::MoveActorDeltaPacket(pk) => pk.as_ref(),
            V898::MovePlayerPacket(pk) => pk.as_ref(),
            V898::MovementEffectPacket(pk) => pk.as_ref(),
            V898::MovementPredictionSyncPacket(pk) => pk.as_ref(),
            V898::MultiplayerSettingsPacket(pk) => pk.as_ref(),
            V898::NetworkChunkPublisherUpdatePacket(pk) => pk.as_ref(),
            V898::NetworkSettingsPacket(pk) => pk.as_ref(),
            V898::NetworkStackLatencyPacket(pk) => pk.as_ref(),
            V898::NpcDialoguePacket(pk) => pk.as_ref(),
            V898::NpcRequestPacket(pk) => pk.as_ref(),
            V898::OnScreenTextureAnimationPacket(pk) => pk.as_ref(),
            V898::OpenSignPacket(pk) => pk.as_ref(),
            V898::PacketViolationWarningPacket(pk) => pk.as_ref(),
            V898::PhotoTransferPacket(pk) => pk.as_ref(),
            V898::PlaySoundPacket(pk) => pk.as_ref(),
            V898::PlayStatusPacket(pk) => pk.as_ref(),
            V898::PlayerActionPacket(pk) => pk.as_ref(),
            V898::PlayerArmorDamagePacket(pk) => pk.as_ref(),
            V898::PlayerAuthInputPacket(pk) => pk.as_ref(),
            V898::PlayerEnchantOptionsPacket(pk) => pk.as_ref(),
            V898::PlayerFogPacket(pk) => pk.as_ref(),
            V898::PlayerHotbarPacket(pk) => pk.as_ref(),
            V898::PlayerListPacket(pk) => pk.as_ref(),
            V898::PlayerLocationPacket(pk) => pk.as_ref(),
            V898::PlayerSkinPacket(pk) => pk.as_ref(),
            V898::PlayerStartItemCooldownPacket(pk) => pk.as_ref(),
            V898::PlayerToggleCrafterSlotRequestPacket(pk) => pk.as_ref(),
            V898::PlayerUpdateEntityOverridesPacket(pk) => pk.as_ref(),
            V898::PlayerVideoCapturePacket(pk) => pk.as_ref(),
            V898::PositionTrackingDBClientRequestPacket(pk) => pk.as_ref(),
            V898::PositionTrackingDBServerBroadcastPacket(pk) => pk.as_ref(),
            V898::PurchaseReceiptPacket(pk) => pk.as_ref(),
            V898::RefreshEntitlementsPacket(pk) => pk.as_ref(),
            V898::RemoveActorPacket(pk) => pk.as_ref(),
            V898::RemoveObjectivePacket(pk) => pk.as_ref(),
            V898::RemoveVolumeEntityPacket(pk) => pk.as_ref(),
            V898::RequestAbilityPacket(pk) => pk.as_ref(),
            V898::RequestChunkRadiusPacket(pk) => pk.as_ref(),
            V898::RequestNetworkSettingsPacket(pk) => pk.as_ref(),
            V898::RequestPermissionsPacket(pk) => pk.as_ref(),
            V898::ResourcePackChunkDataPacket(pk) => pk.as_ref(),
            V898::ResourcePackChunkRequestPacket(pk) => pk.as_ref(),
            V898::ResourcePackClientResponsePacket(pk) => pk.as_ref(),
            V898::ResourcePackDataInfoPacket(pk) => pk.as_ref(),
            V898::ResourcePackStackPacket(pk) => pk.as_ref(),
            V898::ResourcePacksInfoPacket(pk) => pk.as_ref(),
            V898::RespawnPacket(pk) => pk.as_ref(),
            V898::ScriptMessagePacket(pk) => pk.as_ref(),
            V898::ServerBoundDataStorePacket(pk) => pk.as_ref(),
            V898::ServerBoundDiagnosticsPacket(pk) => pk.as_ref(),
            V898::ServerBoundLoadingScreenPacket(pk) => pk.as_ref(),
            V898::ServerBoundPackSettingChangePacket(pk) => pk.as_ref(),
            V898::ServerPlayerPostMovePositionPacket(pk) => pk.as_ref(),
            V898::ServerSettingsRequestPacket(pk) => pk.as_ref(),
            V898::ServerSettingsResponsePacket(pk) => pk.as_ref(),
            V898::ServerStatsPacket(pk) => pk.as_ref(),
            V898::ServerToClientHandshakePacket(pk) => pk.as_ref(),
            V898::SetActorDataPacket(pk) => pk.as_ref(),
            V898::SetActorLinkPacket(pk) => pk.as_ref(),
            V898::SetActorMotionPacket(pk) => pk.as_ref(),
            V898::SetCommandsEnabledPacket(pk) => pk.as_ref(),
            V898::SetDefaultGameTypePacket(pk) => pk.as_ref(),
            V898::SetDifficultyPacket(pk) => pk.as_ref(),
            V898::SetDisplayObjectivePacket(pk) => pk.as_ref(),
            V898::SetHealthPacket(pk) => pk.as_ref(),
            V898::SetHudPacket(pk) => pk.as_ref(),
            V898::SetLastHurtByPacket(pk) => pk.as_ref(),
            V898::SetLocalPlayerAsInitializedPacket(pk) => pk.as_ref(),
            V898::SetPlayerGameTypePacket(pk) => pk.as_ref(),
            V898::SetPlayerInventoryOptionsPacket(pk) => pk.as_ref(),
            V898::SetScorePacket(pk) => pk.as_ref(),
            V898::SetScoreboardIdentityPacket(pk) => pk.as_ref(),
            V898::SetSpawnPositionPacket(pk) => pk.as_ref(),
            V898::SetTimePacket(pk) => pk.as_ref(),
            V898::SetTitlePacket(pk) => pk.as_ref(),
            V898::SettingsCommandPacket(pk) => pk.as_ref(),
            V898::ShowCreditsPacket(pk) => pk.as_ref(),
            V898::ShowProfilePacket(pk) => pk.as_ref(),
            V898::ShowStoreOfferPacket(pk) => pk.as_ref(),
            V898::SimpleEventPacket(pk) => pk.as_ref(),
            V898::SimulationTypePacket(pk) => pk.as_ref(),
            V898::SpawnExperienceOrbPacket(pk) => pk.as_ref(),
            V898::SpawnParticleEffectPacket(pk) => pk.as_ref(),
            V898::StartGamePacket(pk) => pk.as_ref(),
            V898::StopSoundPacket(pk) => pk.as_ref(),
            V898::StructureBlockUpdatePacket(pk) => pk.as_ref(),
            V898::StructureDataRequestPacket(pk) => pk.as_ref(),
            V898::StructureDataResponsePacket(pk) => pk.as_ref(),
            V898::SubChunkPacket(pk) => pk.as_ref(),
            V898::SubChunkRequestPacket(pk) => pk.as_ref(),
            V898::SubClientLoginPacket(pk) => pk.as_ref(),
            V898::SyncActorPropertyPacket(pk) => pk.as_ref(),
            V898::TakeItemActorPacket(pk) => pk.as_ref(),
            V898::TextPacket(pk) => pk.as_ref(),
            V898::TickingAreaLoadStatusPacket(pk) => pk.as_ref(),
            V898::ToastRequestPacket(pk) => pk.as_ref(),
            V898::TransferPlayerPacket(pk) => pk.as_ref(),
            V898::TrimDataPacket(pk) => pk.as_ref(),
            V898::UnlockedRecipesPacket(pk) => pk.as_ref(),
            V898::UpdateAbilitiesPacket(pk) => pk.as_ref(),
            V898::UpdateAdventureSettingsPacket(pk) => pk.as_ref(),
            V898::UpdateAttributesPacket(pk) => pk.as_ref(),
            V898::UpdateBlockPacket(pk) => pk.as_ref(),
            V898::UpdateBlockSyncedPacket(pk) => pk.as_ref(),
            V898::UpdateClientInputLocksPacket(pk) => pk.as_ref(),
            V898::UpdateClientOptionsPacket(pk) => pk.as_ref(),
            V898::UpdateEquipPacket(pk) => pk.as_ref(),
            V898::UpdatePlayerGameTypePacket(pk) => pk.as_ref(),
            V898::UpdateSoftEnumPacket(pk) => pk.as_ref(),
            V898::UpdateSubChunkBlocksPacket(pk) => pk.as_ref(),
            V898::UpdateTradePacket(pk) => pk.as_ref(),
            V898::Unknown(pk) => pk.as_ref(),
        }
    }
}
#[cfg(feature = "packet-dyn")]
impl From<V898> for Box<dyn nexus_protocol_codec::PacketDyn> {
    fn from(val: V898) -> Box<dyn nexus_protocol_codec::PacketDyn> {
        match val {
            V898::ActorEventPacket(pk) => pk,
            V898::ActorPickRequestPacket(pk) => pk,
            V898::AddActorPacket(pk) => pk,
            V898::AddBehaviourTreePacket(pk) => pk,
            V898::AddItemActorPacket(pk) => pk,
            V898::AddPaintingPacket(pk) => pk,
            V898::AddPlayerPacket(pk) => pk,
            V898::AddVolumeEntityPacket(pk) => pk,
            V898::AgentActionEventPacket(pk) => pk,
            V898::AgentAnimationPacket(pk) => pk,
            V898::AnimateEntityPacket(pk) => pk,
            V898::AnimatePacket(pk) => pk,
            V898::AnvilDamagePacket(pk) => pk,
            V898::AutomationClientConnectPacket(pk) => pk,
            V898::AvailableActorIdentifiersPacket(pk) => pk,
            V898::AvailableCommandsPacket(pk) => pk,
            V898::AwardAchievementPacket(pk) => pk,
            V898::BiomeDefinitionListPacket(pk) => pk,
            V898::BlockActorDataPacket(pk) => pk,
            V898::BlockEventPacket(pk) => pk,
            V898::BlockPickRequestPacket(pk) => pk,
            V898::BookEditPacket(pk) => pk,
            V898::BossEventPacket(pk) => pk,
            V898::CameraAimAssistInstructionPacket(pk) => pk,
            V898::CameraAimAssistPacket(pk) => pk,
            V898::CameraAimAssistPresetsPacket(pk) => pk,
            V898::CameraInstructionPacket(pk) => pk,
            V898::CameraPacket(pk) => pk,
            V898::CameraPresetsPacket(pk) => pk,
            V898::CameraShakePacket(pk) => pk,
            V898::ChangeDimensionPacket(pk) => pk,
            V898::ChangeMobPropertyPacket(pk) => pk,
            V898::ChunkRadiusUpdatedPacket(pk) => pk,
            V898::ClientBoundCloseFormPacket(pk) => pk,
            V898::ClientBoundControlSchemeSetPacket(pk) => pk,
            V898::ClientBoundDataStorePacket(pk) => pk,
            V898::ClientBoundDebugRendererPacket(pk) => pk,
            V898::ClientBoundMapItemDataPacket(pk) => pk,
            V898::ClientCacheBlobStatusPacket(pk) => pk,
            V898::ClientCacheMissResponsePacket(pk) => pk,
            V898::ClientCacheStatusPacket(pk) => pk,
            V898::ClientToServerHandshakePacket(pk) => pk,
            V898::CodeBuilderPacket(pk) => pk,
            V898::CodeBuilderSourcePacket(pk) => pk,
            V898::CommandBlockUpdatePacket(pk) => pk,
            V898::CommandOutputPacket(pk) => pk,
            V898::CommandRequestPacket(pk) => pk,
            V898::CompletedUsingItemPacket(pk) => pk,
            V898::ContainerClosePacket(pk) => pk,
            V898::ContainerOpenPacket(pk) => pk,
            V898::ContainerRegistryCleanupPacket(pk) => pk,
            V898::ContainerSetDataPacket(pk) => pk,
            V898::CorrectPlayerMovePredictionPacket(pk) => pk,
            V898::CraftingDataPacket(pk) => pk,
            V898::CreatePhotoPacket(pk) => pk,
            V898::CreativeContentPacket(pk) => pk,
            V898::CurrentStructureFeaturePacket(pk) => pk,
            V898::DeathInfoPacket(pk) => pk,
            V898::DebugDrawerPacket(pk) => pk,
            V898::DebugInfoPacket(pk) => pk,
            V898::DimensionDataPacket(pk) => pk,
            V898::DisconnectPacket(pk) => pk,
            V898::EditorNetworkPacket(pk) => pk,
            V898::EduUriResourcePacket(pk) => pk,
            V898::EducationSettingsPacket(pk) => pk,
            V898::EmoteListPacket(pk) => pk,
            V898::EmotePacket(pk) => pk,
            V898::FeatureRegistryPacket(pk) => pk,
            V898::GameRulesChangedPacket(pk) => pk,
            V898::GameTestRequestPacket(pk) => pk,
            V898::GameTestResultsPacket(pk) => pk,
            V898::GraphicsParameterOverridePacket(pk) => pk,
            V898::GuiDataPickItemPacket(pk) => pk,
            V898::HurtArmorPacket(pk) => pk,
            V898::InteractPacket(pk) => pk,
            V898::InventoryContentPacket(pk) => pk,
            V898::InventorySlotPacket(pk) => pk,
            V898::InventoryTransactionPacket(pk) => pk,
            V898::ItemComponentPacket(pk) => pk,
            V898::ItemStackRequestPacket(pk) => pk,
            V898::ItemStackResponsePacket(pk) => pk,
            V898::JigsawStructureDataPacket(pk) => pk,
            V898::LabTablePacket(pk) => pk,
            V898::LecternUpdatePacket(pk) => pk,
            V898::LegacyTelemetryEventPacket(pk) => pk,
            V898::LessonProgressPacket(pk) => pk,
            V898::LevelChunkPacket(pk) => pk,
            V898::LevelEventGenericPacket(pk) => pk,
            V898::LevelEventPacket(pk) => pk,
            V898::LevelSoundEventPacket(pk) => pk,
            V898::LoginPacket(pk) => pk,
            V898::MapCreateLockedCopyPacket(pk) => pk,
            V898::MapInfoRequestPacket(pk) => pk,
            V898::MobArmorEquipmentPacket(pk) => pk,
            V898::MobEffectPacket(pk) => pk,
            V898::MobEquipmentPacket(pk) => pk,
            V898::ModalFormRequestPacket(pk) => pk,
            V898::ModalFormResponsePacket(pk) => pk,
            V898::MotionPredictionHintsPacket(pk) => pk,
            V898::MoveActorAbsolutePacket(pk) => pk,
            V898::MoveActorDeltaPacket(pk) => pk,
            V898::MovePlayerPacket(pk) => pk,
            V898::MovementEffectPacket(pk) => pk,
            V898::MovementPredictionSyncPacket(pk) => pk,
            V898::MultiplayerSettingsPacket(pk) => pk,
            V898::NetworkChunkPublisherUpdatePacket(pk) => pk,
            V898::NetworkSettingsPacket(pk) => pk,
            V898::NetworkStackLatencyPacket(pk) => pk,
            V898::NpcDialoguePacket(pk) => pk,
            V898::NpcRequestPacket(pk) => pk,
            V898::OnScreenTextureAnimationPacket(pk) => pk,
            V898::OpenSignPacket(pk) => pk,
            V898::PacketViolationWarningPacket(pk) => pk,
            V898::PhotoTransferPacket(pk) => pk,
            V898::PlaySoundPacket(pk) => pk,
            V898::PlayStatusPacket(pk) => pk,
            V898::PlayerActionPacket(pk) => pk,
            V898::PlayerArmorDamagePacket(pk) => pk,
            V898::PlayerAuthInputPacket(pk) => pk,
            V898::PlayerEnchantOptionsPacket(pk) => pk,
            V898::PlayerFogPacket(pk) => pk,
            V898::PlayerHotbarPacket(pk) => pk,
            V898::PlayerListPacket(pk) => pk,
            V898::PlayerLocationPacket(pk) => pk,
            V898::PlayerSkinPacket(pk) => pk,
            V898::PlayerStartItemCooldownPacket(pk) => pk,
            V898::PlayerToggleCrafterSlotRequestPacket(pk) => pk,
            V898::PlayerUpdateEntityOverridesPacket(pk) => pk,
            V898::PlayerVideoCapturePacket(pk) => pk,
            V898::PositionTrackingDBClientRequestPacket(pk) => pk,
            V898::PositionTrackingDBServerBroadcastPacket(pk) => pk,
            V898::PurchaseReceiptPacket(pk) => pk,
            V898::RefreshEntitlementsPacket(pk) => pk,
            V898::RemoveActorPacket(pk) => pk,
            V898::RemoveObjectivePacket(pk) => pk,
            V898::RemoveVolumeEntityPacket(pk) => pk,
            V898::RequestAbilityPacket(pk) => pk,
            V898::RequestChunkRadiusPacket(pk) => pk,
            V898::RequestNetworkSettingsPacket(pk) => pk,
            V898::RequestPermissionsPacket(pk) => pk,
            V898::ResourcePackChunkDataPacket(pk) => pk,
            V898::ResourcePackChunkRequestPacket(pk) => pk,
            V898::ResourcePackClientResponsePacket(pk) => pk,
            V898::ResourcePackDataInfoPacket(pk) => pk,
            V898::ResourcePackStackPacket(pk) => pk,
            V898::ResourcePacksInfoPacket(pk) => pk,
            V898::RespawnPacket(pk) => pk,
            V898::ScriptMessagePacket(pk) => pk,
            V898::ServerBoundDataStorePacket(pk) => pk,
            V898::ServerBoundDiagnosticsPacket(pk) => pk,
            V898::ServerBoundLoadingScreenPacket(pk) => pk,
            V898::ServerBoundPackSettingChangePacket(pk) => pk,
            V898::ServerPlayerPostMovePositionPacket(pk) => pk,
            V898::ServerSettingsRequestPacket(pk) => pk,
            V898::ServerSettingsResponsePacket(pk) => pk,
            V898::ServerStatsPacket(pk) => pk,
            V898::ServerToClientHandshakePacket(pk) => pk,
            V898::SetActorDataPacket(pk) => pk,
            V898::SetActorLinkPacket(pk) => pk,
            V898::SetActorMotionPacket(pk) => pk,
            V898::SetCommandsEnabledPacket(pk) => pk,
            V898::SetDefaultGameTypePacket(pk) => pk,
            V898::SetDifficultyPacket(pk) => pk,
            V898::SetDisplayObjectivePacket(pk) => pk,
            V898::SetHealthPacket(pk) => pk,
            V898::SetHudPacket(pk) => pk,
            V898::SetLastHurtByPacket(pk) => pk,
            V898::SetLocalPlayerAsInitializedPacket(pk) => pk,
            V898::SetPlayerGameTypePacket(pk) => pk,
            V898::SetPlayerInventoryOptionsPacket(pk) => pk,
            V898::SetScorePacket(pk) => pk,
            V898::SetScoreboardIdentityPacket(pk) => pk,
            V898::SetSpawnPositionPacket(pk) => pk,
            V898::SetTimePacket(pk) => pk,
            V898::SetTitlePacket(pk) => pk,
            V898::SettingsCommandPacket(pk) => pk,
            V898::ShowCreditsPacket(pk) => pk,
            V898::ShowProfilePacket(pk) => pk,
            V898::ShowStoreOfferPacket(pk) => pk,
            V898::SimpleEventPacket(pk) => pk,
            V898::SimulationTypePacket(pk) => pk,
            V898::SpawnExperienceOrbPacket(pk) => pk,
            V898::SpawnParticleEffectPacket(pk) => pk,
            V898::StartGamePacket(pk) => pk,
            V898::StopSoundPacket(pk) => pk,
            V898::StructureBlockUpdatePacket(pk) => pk,
            V898::StructureDataRequestPacket(pk) => pk,
            V898::StructureDataResponsePacket(pk) => pk,
            V898::SubChunkPacket(pk) => pk,
            V898::SubChunkRequestPacket(pk) => pk,
            V898::SubClientLoginPacket(pk) => pk,
            V898::SyncActorPropertyPacket(pk) => pk,
            V898::TakeItemActorPacket(pk) => pk,
            V898::TextPacket(pk) => pk,
            V898::TickingAreaLoadStatusPacket(pk) => pk,
            V898::ToastRequestPacket(pk) => pk,
            V898::TransferPlayerPacket(pk) => pk,
            V898::TrimDataPacket(pk) => pk,
            V898::UnlockedRecipesPacket(pk) => pk,
            V898::UpdateAbilitiesPacket(pk) => pk,
            V898::UpdateAdventureSettingsPacket(pk) => pk,
            V898::UpdateAttributesPacket(pk) => pk,
            V898::UpdateBlockPacket(pk) => pk,
            V898::UpdateBlockSyncedPacket(pk) => pk,
            V898::UpdateClientInputLocksPacket(pk) => pk,
            V898::UpdateClientOptionsPacket(pk) => pk,
            V898::UpdateEquipPacket(pk) => pk,
            V898::UpdatePlayerGameTypePacket(pk) => pk,
            V898::UpdateSoftEnumPacket(pk) => pk,
            V898::UpdateSubChunkBlocksPacket(pk) => pk,
            V898::UpdateTradePacket(pk) => pk,
            V898::Unknown(pk) => pk,
        }
    }
}
