#![allow(unused, clippy::too_many_lines)]
use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_traits::ProtoVersionEnums;
use nexus_protocol_traits::ProtoVersionPackets;
use nexus_protocol_traits::ProtoVersionTypes;
#[derive(Clone, std::fmt::Debug)]
pub enum V1001 {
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
    CameraAimAssistActorPriorityPacket(
        Box<<Self as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket>,
    ),
    CameraAimAssistInstructionPacket(
        Box<<Self as ProtoVersionPackets>::CameraAimAssistInstructionPacket>,
    ),
    CameraAimAssistPacket(Box<<Self as ProtoVersionPackets>::CameraAimAssistPacket>),
    CameraAimAssistPresetsPacket(Box<<Self as ProtoVersionPackets>::CameraAimAssistPresetsPacket>),
    CameraInstructionPacket(Box<<Self as ProtoVersionPackets>::CameraInstructionPacket>),
    CameraPacket(Box<<Self as ProtoVersionPackets>::CameraPacket>),
    CameraPresetsPacket(Box<<Self as ProtoVersionPackets>::CameraPresetsPacket>),
    CameraShakePacket(Box<<Self as ProtoVersionPackets>::CameraShakePacket>),
    CameraSplinePacket(Box<<Self as ProtoVersionPackets>::CameraSplinePacket>),
    ChangeDimensionPacket(Box<<Self as ProtoVersionPackets>::ChangeDimensionPacket>),
    ChangeMobPropertyPacket(Box<<Self as ProtoVersionPackets>::ChangeMobPropertyPacket>),
    ChunkRadiusUpdatedPacket(Box<<Self as ProtoVersionPackets>::ChunkRadiusUpdatedPacket>),
    ClientBoundAttributeLayerSyncPacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket>,
    ),
    ClientBoundCloseFormPacket(Box<<Self as ProtoVersionPackets>::ClientBoundCloseFormPacket>),
    ClientBoundControlSchemeSetPacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket>,
    ),
    ClientBoundDataDrivenUICloseScreenPacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket>,
    ),
    ClientBoundDataDrivenUIReloadPacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket>,
    ),
    ClientBoundDataDrivenUIShowScreenPacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket>,
    ),
    ClientBoundDataStorePacket(Box<<Self as ProtoVersionPackets>::ClientBoundDataStorePacket>),
    ClientBoundDebugRendererPacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundDebugRendererPacket>,
    ),
    ClientBoundMapItemDataPacket(Box<<Self as ProtoVersionPackets>::ClientBoundMapItemDataPacket>),
    ClientBoundTextureShiftPacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundTextureShiftPacket>,
    ),
    ClientBoundUpdateSoundDataPacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket>,
    ),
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
    LocatorBarPacket(Box<<Self as ProtoVersionPackets>::LocatorBarPacket>),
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
    PartyChangedPacket(Box<<Self as ProtoVersionPackets>::PartyChangedPacket>),
    PartyDestinationCookieResponsePacket(
        Box<<Self as ProtoVersionPackets>::PartyDestinationCookieResponsePacket>,
    ),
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
    ResourcePacksReadyForValidationPacket(
        Box<<Self as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket>,
    ),
    RespawnPacket(Box<<Self as ProtoVersionPackets>::RespawnPacket>),
    ScriptMessagePacket(Box<<Self as ProtoVersionPackets>::ScriptMessagePacket>),
    SendPartyDestinationCookiePacket(
        Box<<Self as ProtoVersionPackets>::SendPartyDestinationCookiePacket>,
    ),
    ServerBoundDataDrivenClosedPacket(
        Box<<Self as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket>,
    ),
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
    ServerPresenceInfoPacket(Box<<Self as ProtoVersionPackets>::ServerPresenceInfoPacket>),
    ServerSettingsRequestPacket(Box<<Self as ProtoVersionPackets>::ServerSettingsRequestPacket>),
    ServerSettingsResponsePacket(Box<<Self as ProtoVersionPackets>::ServerSettingsResponsePacket>),
    ServerStatsPacket(Box<<Self as ProtoVersionPackets>::ServerStatsPacket>),
    ServerStoreInfoPacket(Box<<Self as ProtoVersionPackets>::ServerStoreInfoPacket>),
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
    SyncWorldClocksPacket(Box<<Self as ProtoVersionPackets>::SyncWorldClocksPacket>),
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
    VoxelShapesPacket(Box<<Self as ProtoVersionPackets>::VoxelShapesPacket>),
    Unknown(Box<nexus_protocol_codec::UnknownPacket>),
}
impl nexus_protocol_codec::Packets for V1001 {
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
            V1001::ActorEventPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ActorPickRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorPickRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AddActorPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddActorPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AddBehaviourTreePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddBehaviourTreePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AddItemActorPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddItemActorPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AddPaintingPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPaintingPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AddPlayerPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPlayerPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AddVolumeEntityPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddVolumeEntityPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AgentActionEventPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentActionEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AgentAnimationPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentAnimationPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AnimateEntityPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimateEntityPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AnimatePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimatePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AnvilDamagePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnvilDamagePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AutomationClientConnectPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AutomationClientConnectPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AvailableActorIdentifiersPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableActorIdentifiersPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AvailableCommandsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableCommandsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::AwardAchievementPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AwardAchievementPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::BiomeDefinitionListPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BiomeDefinitionListPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::BlockActorDataPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockActorDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::BlockEventPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::BlockPickRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockPickRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::BookEditPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BookEditPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::BossEventPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BossEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CameraAimAssistActorPriorityPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistActorPriorityPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CameraAimAssistInstructionPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistInstructionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CameraAimAssistPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CameraAimAssistPresetsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPresetsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CameraInstructionPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraInstructionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CameraPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CameraPresetsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPresetsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CameraShakePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraShakePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CameraSplinePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraSplinePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ChangeDimensionPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeDimensionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ChangeMobPropertyPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeMobPropertyPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ChunkRadiusUpdatedPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChunkRadiusUpdatedPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientBoundAttributeLayerSyncPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundAttributeLayerSyncPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientBoundCloseFormPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundCloseFormPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientBoundControlSchemeSetPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundControlSchemeSetPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientBoundDataDrivenUICloseScreenPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ClientBoundDataDrivenUICloseScreenPacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientBoundDataDrivenUIReloadPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDataDrivenUIReloadPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientBoundDataDrivenUIShowScreenPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ClientBoundDataDrivenUIShowScreenPacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientBoundDataStorePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDataStorePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientBoundDebugRendererPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDebugRendererPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientBoundMapItemDataPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundMapItemDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientBoundTextureShiftPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundTextureShiftPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientBoundUpdateSoundDataPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundUpdateSoundDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientCacheBlobStatusPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheBlobStatusPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientCacheMissResponsePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheMissResponsePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientCacheStatusPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheStatusPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ClientToServerHandshakePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientToServerHandshakePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CodeBuilderPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CodeBuilderSourcePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderSourcePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CommandBlockUpdatePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandBlockUpdatePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CommandOutputPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandOutputPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CommandRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CompletedUsingItemPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CompletedUsingItemPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ContainerClosePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerClosePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ContainerOpenPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerOpenPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ContainerRegistryCleanupPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerRegistryCleanupPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ContainerSetDataPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerSetDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CorrectPlayerMovePredictionPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CorrectPlayerMovePredictionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CraftingDataPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CraftingDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CreatePhotoPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreatePhotoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CreativeContentPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreativeContentPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::CurrentStructureFeaturePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CurrentStructureFeaturePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::DeathInfoPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DeathInfoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::DebugDrawerPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugDrawerPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::DebugInfoPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugInfoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::DimensionDataPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DimensionDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::DisconnectPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DisconnectPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::EditorNetworkPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EditorNetworkPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::EduUriResourcePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EduUriResourcePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::EducationSettingsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EducationSettingsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::EmoteListPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmoteListPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::EmotePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmotePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::FeatureRegistryPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(FeatureRegistryPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::GameRulesChangedPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameRulesChangedPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::GameTestRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::GameTestResultsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestResultsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::GraphicsParameterOverridePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GraphicsParameterOverridePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::GuiDataPickItemPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GuiDataPickItemPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::HurtArmorPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(HurtArmorPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::InteractPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InteractPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::InventoryContentPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryContentPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::InventorySlotPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventorySlotPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::InventoryTransactionPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryTransactionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ItemComponentPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemComponentPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ItemStackRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ItemStackResponsePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackResponsePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::JigsawStructureDataPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(JigsawStructureDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::LabTablePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LabTablePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::LecternUpdatePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LecternUpdatePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::LegacyTelemetryEventPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LegacyTelemetryEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::LessonProgressPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LessonProgressPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::LevelChunkPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelChunkPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::LevelEventGenericPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventGenericPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::LevelEventPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::LevelSoundEventPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::LocatorBarPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LocatorBarPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::LoginPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LoginPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::MapCreateLockedCopyPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapCreateLockedCopyPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::MapInfoRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapInfoRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::MobArmorEquipmentPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobArmorEquipmentPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::MobEffectPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEffectPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::MobEquipmentPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEquipmentPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ModalFormRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ModalFormResponsePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormResponsePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::MotionPredictionHintsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MotionPredictionHintsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::MoveActorAbsolutePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorAbsolutePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::MoveActorDeltaPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorDeltaPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::MovePlayerPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovePlayerPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::MovementEffectPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementEffectPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::MovementPredictionSyncPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementPredictionSyncPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::MultiplayerSettingsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MultiplayerSettingsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::NetworkChunkPublisherUpdatePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkChunkPublisherUpdatePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::NetworkSettingsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkSettingsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::NetworkStackLatencyPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkStackLatencyPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::NpcDialoguePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcDialoguePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::NpcRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::OnScreenTextureAnimationPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OnScreenTextureAnimationPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::OpenSignPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OpenSignPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PacketViolationWarningPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PacketViolationWarningPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PartyChangedPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PartyChangedPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PartyDestinationCookieResponsePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PartyDestinationCookieResponsePacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PhotoTransferPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PhotoTransferPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlaySoundPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlaySoundPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayStatusPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayStatusPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerActionPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerActionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerArmorDamagePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerArmorDamagePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerAuthInputPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerAuthInputPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerEnchantOptionsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerEnchantOptionsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerFogPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerFogPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerHotbarPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerHotbarPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerListPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerListPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerLocationPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerLocationPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerSkinPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerSkinPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerStartItemCooldownPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerStartItemCooldownPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerToggleCrafterSlotRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PlayerToggleCrafterSlotRequestPacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerUpdateEntityOverridesPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerUpdateEntityOverridesPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PlayerVideoCapturePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerVideoCapturePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PositionTrackingDBClientRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBClientRequestPacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PositionTrackingDBServerBroadcastPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBServerBroadcastPacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::PurchaseReceiptPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PurchaseReceiptPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::RefreshEntitlementsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RefreshEntitlementsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::RemoveActorPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveActorPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::RemoveObjectivePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveObjectivePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::RemoveVolumeEntityPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveVolumeEntityPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::RequestAbilityPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestAbilityPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::RequestChunkRadiusPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestChunkRadiusPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::RequestNetworkSettingsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestNetworkSettingsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::RequestPermissionsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestPermissionsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ResourcePackChunkDataPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ResourcePackChunkRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ResourcePackClientResponsePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackClientResponsePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ResourcePackDataInfoPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackDataInfoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ResourcePackStackPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackStackPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ResourcePacksInfoPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePacksInfoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ResourcePacksReadyForValidationPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ResourcePacksReadyForValidationPacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::RespawnPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RespawnPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ScriptMessagePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ScriptMessagePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SendPartyDestinationCookiePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SendPartyDestinationCookiePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ServerBoundDataDrivenClosedPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDataDrivenClosedPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ServerBoundDataStorePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDataStorePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ServerBoundDiagnosticsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDiagnosticsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ServerBoundLoadingScreenPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundLoadingScreenPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ServerBoundPackSettingChangePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundPackSettingChangePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ServerPlayerPostMovePositionPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPlayerPostMovePositionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ServerPresenceInfoPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPresenceInfoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ServerSettingsRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ServerSettingsResponsePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsResponsePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ServerStatsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStatsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ServerStoreInfoPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStoreInfoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ServerToClientHandshakePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerToClientHandshakePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetActorDataPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetActorLinkPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorLinkPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetActorMotionPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorMotionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetCommandsEnabledPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetCommandsEnabledPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetDefaultGameTypePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDefaultGameTypePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetDifficultyPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDifficultyPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetDisplayObjectivePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDisplayObjectivePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetHealthPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHealthPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetHudPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHudPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetLastHurtByPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLastHurtByPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetLocalPlayerAsInitializedPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLocalPlayerAsInitializedPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetPlayerGameTypePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerGameTypePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetPlayerInventoryOptionsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerInventoryOptionsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetScorePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScorePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetScoreboardIdentityPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScoreboardIdentityPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetSpawnPositionPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetSpawnPositionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetTimePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTimePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SetTitlePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTitlePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SettingsCommandPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SettingsCommandPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ShowCreditsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowCreditsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ShowProfilePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowProfilePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ShowStoreOfferPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowStoreOfferPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SimpleEventPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimpleEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SimulationTypePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimulationTypePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SpawnExperienceOrbPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnExperienceOrbPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SpawnParticleEffectPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnParticleEffectPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::StartGamePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StartGamePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::StopSoundPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StopSoundPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::StructureBlockUpdatePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureBlockUpdatePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::StructureDataRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::StructureDataResponsePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataResponsePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SubChunkPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SubChunkRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SubClientLoginPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubClientLoginPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SyncActorPropertyPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncActorPropertyPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::SyncWorldClocksPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncWorldClocksPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::TakeItemActorPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TakeItemActorPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::TextPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TextPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::TickingAreaLoadStatusPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TickingAreaLoadStatusPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::ToastRequestPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ToastRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::TransferPlayerPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TransferPlayerPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::TrimDataPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TrimDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UnlockedRecipesPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UnlockedRecipesPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UpdateAbilitiesPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAbilitiesPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UpdateAdventureSettingsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAdventureSettingsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UpdateAttributesPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAttributesPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UpdateBlockPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UpdateBlockSyncedPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockSyncedPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UpdateClientInputLocksPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientInputLocksPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UpdateClientOptionsPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientOptionsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UpdateEquipPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateEquipPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UpdatePlayerGameTypePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdatePlayerGameTypePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UpdateSoftEnumPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSoftEnumPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UpdateSubChunkBlocksPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSubChunkBlocksPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::UpdateTradePacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateTradePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::VoxelShapesPacket(pk) => {
                match <<V1001 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(VoxelShapesPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V1001::Unknown(pk) => {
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
            <<V1001 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ActorEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ActorPickRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorPickRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AddActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddActorPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AddBehaviourTreePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddBehaviourTreePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AddItemActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddItemActorPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AddPaintingPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPaintingPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AddPlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPlayerPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AddVolumeEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddVolumeEntityPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AgentActionEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentActionEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AgentAnimationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentAnimationPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AnimateEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimateEntityPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AnimatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimatePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AnvilDamagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnvilDamagePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AutomationClientConnectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AutomationClientConnectPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AvailableActorIdentifiersPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableActorIdentifiersPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AvailableCommandsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableCommandsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::AwardAchievementPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AwardAchievementPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::BiomeDefinitionListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BiomeDefinitionListPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::BlockActorDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockActorDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::BlockEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::BlockPickRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockPickRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::BookEditPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BookEditPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::BossEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BossEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CameraAimAssistActorPriorityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistActorPriorityPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CameraAimAssistInstructionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistInstructionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CameraAimAssistPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CameraAimAssistPresetsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPresetsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CameraInstructionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraInstructionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CameraPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CameraPresetsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPresetsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CameraShakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraShakePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CameraSplinePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraSplinePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ChangeDimensionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeDimensionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ChangeMobPropertyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeMobPropertyPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ChunkRadiusUpdatedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChunkRadiusUpdatedPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientBoundAttributeLayerSyncPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundAttributeLayerSyncPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientBoundCloseFormPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundCloseFormPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientBoundControlSchemeSetPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundControlSchemeSetPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => {
                        V1001::ClientBoundDataDrivenUICloseScreenPacket(Box::new(pk))
                    }
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ClientBoundDataDrivenUICloseScreenPacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientBoundDataDrivenUIReloadPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDataDrivenUIReloadPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => {
                        V1001::ClientBoundDataDrivenUIShowScreenPacket(Box::new(pk))
                    }
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ClientBoundDataDrivenUIShowScreenPacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientBoundDataStorePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDataStorePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientBoundDebugRendererPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDebugRendererPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientBoundMapItemDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundMapItemDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientBoundTextureShiftPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundTextureShiftPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientBoundUpdateSoundDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundUpdateSoundDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientCacheBlobStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheBlobStatusPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientCacheMissResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheMissResponsePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientCacheStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheStatusPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ClientToServerHandshakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientToServerHandshakePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CodeBuilderPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CodeBuilderSourcePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderSourcePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CommandBlockUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandBlockUpdatePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CommandOutputPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandOutputPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CommandRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CompletedUsingItemPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CompletedUsingItemPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ContainerClosePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerClosePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ContainerOpenPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerOpenPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ContainerRegistryCleanupPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerRegistryCleanupPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ContainerSetDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerSetDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CorrectPlayerMovePredictionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CorrectPlayerMovePredictionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CraftingDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CraftingDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CreatePhotoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreatePhotoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CreativeContentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreativeContentPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::CurrentStructureFeaturePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CurrentStructureFeaturePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::DeathInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DeathInfoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::DebugDrawerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugDrawerPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::DebugInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugInfoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::DimensionDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DimensionDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::DisconnectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DisconnectPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::EditorNetworkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EditorNetworkPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::EduUriResourcePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EduUriResourcePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::EducationSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EducationSettingsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::EmoteListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmoteListPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::EmotePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmotePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::FeatureRegistryPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(FeatureRegistryPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::GameRulesChangedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameRulesChangedPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::GameTestRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::GameTestResultsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestResultsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::GraphicsParameterOverridePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GraphicsParameterOverridePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::GuiDataPickItemPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GuiDataPickItemPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::HurtArmorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(HurtArmorPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::InteractPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InteractPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::InventoryContentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryContentPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::InventorySlotPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventorySlotPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::InventoryTransactionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryTransactionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ItemComponentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemComponentPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ItemStackRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ItemStackResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackResponsePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::JigsawStructureDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(JigsawStructureDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::LabTablePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LabTablePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::LecternUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LecternUpdatePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::LegacyTelemetryEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LegacyTelemetryEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::LessonProgressPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LessonProgressPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::LevelChunkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelChunkPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::LevelEventGenericPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventGenericPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::LevelEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::LevelSoundEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::LocatorBarPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LocatorBarPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::LoginPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LoginPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::MapCreateLockedCopyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapCreateLockedCopyPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::MapInfoRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapInfoRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::MobArmorEquipmentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobArmorEquipmentPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::MobEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEffectPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::MobEquipmentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEquipmentPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ModalFormRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ModalFormResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormResponsePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::MotionPredictionHintsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MotionPredictionHintsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::MoveActorAbsolutePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorAbsolutePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::MoveActorDeltaPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorDeltaPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::MovePlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovePlayerPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::MovementEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementEffectPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::MovementPredictionSyncPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementPredictionSyncPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::MultiplayerSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MultiplayerSettingsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::NetworkChunkPublisherUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkChunkPublisherUpdatePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::NetworkSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkSettingsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::NetworkStackLatencyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkStackLatencyPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::NpcDialoguePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcDialoguePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::NpcRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::OnScreenTextureAnimationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OnScreenTextureAnimationPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::OpenSignPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OpenSignPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PacketViolationWarningPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PacketViolationWarningPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PartyChangedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PartyChangedPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PartyDestinationCookieResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PartyDestinationCookieResponsePacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PhotoTransferPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PhotoTransferPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlaySoundPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlaySoundPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayStatusPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerActionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerActionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerArmorDamagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerArmorDamagePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerAuthInputPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerAuthInputPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerEnchantOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerEnchantOptionsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerFogPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerFogPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerHotbarPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerHotbarPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerListPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerLocationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerLocationPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerSkinPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerSkinPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerStartItemCooldownPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerStartItemCooldownPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerToggleCrafterSlotRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PlayerToggleCrafterSlotRequestPacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerUpdateEntityOverridesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerUpdateEntityOverridesPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PlayerVideoCapturePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerVideoCapturePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PositionTrackingDBClientRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBClientRequestPacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => {
                        V1001::PositionTrackingDBServerBroadcastPacket(Box::new(pk))
                    }
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBServerBroadcastPacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::PurchaseReceiptPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PurchaseReceiptPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::RefreshEntitlementsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RefreshEntitlementsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::RemoveActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveActorPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::RemoveObjectivePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveObjectivePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::RemoveVolumeEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveVolumeEntityPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::RequestAbilityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestAbilityPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::RequestChunkRadiusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestChunkRadiusPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::RequestNetworkSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestNetworkSettingsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::RequestPermissionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestPermissionsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ResourcePackChunkDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ResourcePackChunkRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ResourcePackClientResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackClientResponsePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ResourcePackDataInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackDataInfoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ResourcePackStackPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackStackPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ResourcePacksInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePacksInfoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ResourcePacksReadyForValidationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ResourcePacksReadyForValidationPacket
                            ),
                            packet_id: <<V1001 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::RespawnPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RespawnPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ScriptMessagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ScriptMessagePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SendPartyDestinationCookiePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SendPartyDestinationCookiePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ServerBoundDataDrivenClosedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDataDrivenClosedPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ServerBoundDataStorePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDataStorePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ServerBoundDiagnosticsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDiagnosticsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ServerBoundLoadingScreenPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundLoadingScreenPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ServerBoundPackSettingChangePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundPackSettingChangePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ServerPlayerPostMovePositionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPlayerPostMovePositionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ServerPresenceInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPresenceInfoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ServerSettingsRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ServerSettingsResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsResponsePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ServerStatsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStatsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ServerStoreInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStoreInfoPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ServerToClientHandshakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerToClientHandshakePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetActorDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetActorLinkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorLinkPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetActorMotionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorMotionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetCommandsEnabledPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetCommandsEnabledPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetDefaultGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDefaultGameTypePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetDifficultyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDifficultyPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetDisplayObjectivePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDisplayObjectivePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetHealthPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHealthPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetHudPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHudPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetLastHurtByPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLastHurtByPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetLocalPlayerAsInitializedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLocalPlayerAsInitializedPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetPlayerGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerGameTypePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetPlayerInventoryOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerInventoryOptionsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetScorePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScorePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetScoreboardIdentityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScoreboardIdentityPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetSpawnPositionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetSpawnPositionPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetTimePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTimePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SetTitlePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTitlePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SettingsCommandPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SettingsCommandPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ShowCreditsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowCreditsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ShowProfilePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowProfilePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ShowStoreOfferPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowStoreOfferPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SimpleEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimpleEventPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SimulationTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimulationTypePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SpawnExperienceOrbPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnExperienceOrbPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SpawnParticleEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnParticleEffectPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::StartGamePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StartGamePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::StopSoundPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StopSoundPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::StructureBlockUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureBlockUpdatePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::StructureDataRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::StructureDataResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataResponsePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SubChunkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SubChunkRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SubClientLoginPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubClientLoginPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SyncActorPropertyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncActorPropertyPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::SyncWorldClocksPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncWorldClocksPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::TakeItemActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TakeItemActorPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::TextPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TextPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::TickingAreaLoadStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TickingAreaLoadStatusPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::ToastRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ToastRequestPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::TransferPlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TransferPlayerPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::TrimDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TrimDataPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UnlockedRecipesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UnlockedRecipesPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UpdateAbilitiesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAbilitiesPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UpdateAdventureSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAdventureSettingsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UpdateAttributesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAttributesPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UpdateBlockPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UpdateBlockSyncedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockSyncedPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UpdateClientInputLocksPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientInputLocksPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UpdateClientOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientOptionsPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UpdateEquipPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateEquipPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UpdatePlayerGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdatePlayerGameTypePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UpdateSoftEnumPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSoftEnumPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UpdateSubChunkBlocksPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSubChunkBlocksPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::UpdateTradePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateTradePacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V1001 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V1001 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V1001::VoxelShapesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(VoxelShapesPacket),
                            packet_id: <<V1001 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::Packet>::ID,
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
                V1001::Unknown(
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
                V1001::ActorEventPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ActorPickRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AddActorPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AddBehaviourTreePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AddItemActorPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AddPaintingPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AddPlayerPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AddVolumeEntityPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AgentActionEventPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AgentAnimationPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AnimateEntityPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AnimatePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AnvilDamagePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AutomationClientConnectPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AvailableActorIdentifiersPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AvailableCommandsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::AwardAchievementPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::BiomeDefinitionListPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::BlockActorDataPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::BlockEventPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::BlockPickRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::BookEditPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::BossEventPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CameraAimAssistActorPriorityPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CameraAimAssistInstructionPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CameraAimAssistPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CameraAimAssistPresetsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CameraInstructionPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CameraPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CameraPresetsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CameraShakePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CameraSplinePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ChangeDimensionPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ChangeMobPropertyPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ChunkRadiusUpdatedPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientBoundAttributeLayerSyncPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientBoundCloseFormPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientBoundControlSchemeSetPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientBoundDataDrivenUICloseScreenPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientBoundDataDrivenUIReloadPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientBoundDataDrivenUIShowScreenPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientBoundDataStorePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientBoundDebugRendererPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientBoundMapItemDataPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientBoundTextureShiftPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientBoundUpdateSoundDataPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientCacheBlobStatusPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientCacheMissResponsePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientCacheStatusPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ClientToServerHandshakePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CodeBuilderPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CodeBuilderSourcePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CommandBlockUpdatePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CommandOutputPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CommandRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CompletedUsingItemPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ContainerClosePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ContainerOpenPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ContainerRegistryCleanupPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ContainerSetDataPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CorrectPlayerMovePredictionPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CraftingDataPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CreatePhotoPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CreativeContentPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::CurrentStructureFeaturePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::DeathInfoPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::DebugDrawerPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::DebugInfoPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::DimensionDataPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::DisconnectPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::EditorNetworkPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::EduUriResourcePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::EducationSettingsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::EmoteListPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::EmotePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::FeatureRegistryPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::GameRulesChangedPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::GameTestRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::GameTestResultsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::GraphicsParameterOverridePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::GuiDataPickItemPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::HurtArmorPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::InteractPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::InventoryContentPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::InventorySlotPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::InventoryTransactionPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ItemComponentPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ItemStackRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ItemStackResponsePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::JigsawStructureDataPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::LabTablePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::LecternUpdatePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::LegacyTelemetryEventPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::LessonProgressPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::LevelChunkPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::LevelEventGenericPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::LevelEventPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::LevelSoundEventPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::LocatorBarPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::LoginPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::MapCreateLockedCopyPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::MapInfoRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::MobArmorEquipmentPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::MobEffectPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::MobEquipmentPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ModalFormRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ModalFormResponsePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::MotionPredictionHintsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::MoveActorAbsolutePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::MoveActorDeltaPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::MovePlayerPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::MovementEffectPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::MovementPredictionSyncPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::MultiplayerSettingsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::NetworkChunkPublisherUpdatePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::NetworkSettingsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::NetworkStackLatencyPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::NpcDialoguePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::NpcRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::OnScreenTextureAnimationPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::OpenSignPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PacketViolationWarningPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PartyChangedPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PartyDestinationCookieResponsePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PhotoTransferPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlaySoundPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayStatusPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerActionPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerArmorDamagePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerAuthInputPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerEnchantOptionsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerFogPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerHotbarPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerListPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerLocationPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerSkinPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerStartItemCooldownPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerToggleCrafterSlotRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerUpdateEntityOverridesPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PlayerVideoCapturePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PositionTrackingDBClientRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PositionTrackingDBServerBroadcastPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::PurchaseReceiptPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::RefreshEntitlementsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::RemoveActorPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::RemoveObjectivePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::RemoveVolumeEntityPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::RequestAbilityPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::RequestChunkRadiusPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::RequestNetworkSettingsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::RequestPermissionsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ResourcePackChunkDataPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ResourcePackChunkRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ResourcePackClientResponsePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ResourcePackDataInfoPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ResourcePackStackPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ResourcePacksInfoPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ResourcePacksReadyForValidationPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::RespawnPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ScriptMessagePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SendPartyDestinationCookiePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ServerBoundDataDrivenClosedPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ServerBoundDataStorePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ServerBoundDiagnosticsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ServerBoundLoadingScreenPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ServerBoundPackSettingChangePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ServerPlayerPostMovePositionPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ServerPresenceInfoPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ServerSettingsRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ServerSettingsResponsePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ServerStatsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ServerStoreInfoPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ServerToClientHandshakePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetActorDataPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetActorLinkPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetActorMotionPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetCommandsEnabledPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetDefaultGameTypePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetDifficultyPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetDisplayObjectivePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetHealthPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetHudPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetLastHurtByPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetLocalPlayerAsInitializedPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetPlayerGameTypePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetPlayerInventoryOptionsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetScorePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetScoreboardIdentityPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetSpawnPositionPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetTimePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SetTitlePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SettingsCommandPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ShowCreditsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ShowProfilePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ShowStoreOfferPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SimpleEventPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SimulationTypePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SpawnExperienceOrbPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SpawnParticleEffectPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::StartGamePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::StopSoundPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::StructureBlockUpdatePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::StructureDataRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::StructureDataResponsePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SubChunkPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SubChunkRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SubClientLoginPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SyncActorPropertyPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::SyncWorldClocksPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::TakeItemActorPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::TextPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::TickingAreaLoadStatusPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::ToastRequestPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::TransferPlayerPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::TrimDataPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UnlockedRecipesPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UpdateAbilitiesPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UpdateAdventureSettingsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UpdateAttributesPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UpdateBlockPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UpdateBlockSyncedPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UpdateClientInputLocksPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UpdateClientOptionsPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UpdateEquipPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UpdatePlayerGameTypePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UpdateSoftEnumPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UpdateSubChunkBlocksPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::UpdateTradePacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::VoxelShapesPacket(pk) => {
                    <<V1001 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V1001::Unknown(pk) => pk.buf.len(),
            }
    }
    #[inline]
    fn id(&self) -> u16 {
        match self {
            V1001::ActorEventPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ActorPickRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AddActorPacket(_) => {
                <<V1001 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AddBehaviourTreePacket(_) => {
                <<V1001 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AddItemActorPacket(_) => {
                <<V1001 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AddPaintingPacket(_) => {
                <<V1001 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AddPlayerPacket(_) => {
                <<V1001 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AddVolumeEntityPacket(_) => {
                <<V1001 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AgentActionEventPacket(_) => {
                <<V1001 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AgentAnimationPacket(_) => {
                <<V1001 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AnimateEntityPacket(_) => {
                <<V1001 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AnimatePacket(_) => {
                <<V1001 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AnvilDamagePacket(_) => {
                <<V1001 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AutomationClientConnectPacket(_) => {
                <<V1001 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AvailableActorIdentifiersPacket(_) => {
                <<V1001 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AvailableCommandsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::AwardAchievementPacket(_) => {
                <<V1001 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::BiomeDefinitionListPacket(_) => {
                <<V1001 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::BlockActorDataPacket(_) => {
                <<V1001 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::BlockEventPacket(_) => {
                <<V1001 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::BlockPickRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::BookEditPacket(_) => {
                <<V1001 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::BossEventPacket(_) => {
                <<V1001 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CameraAimAssistActorPriorityPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CameraAimAssistInstructionPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CameraAimAssistPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CameraAimAssistPresetsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CameraInstructionPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CameraPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CameraPresetsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CameraShakePacket(_) => {
                <<V1001 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CameraSplinePacket(_) => {
                <<V1001 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ChangeDimensionPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ChangeMobPropertyPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ChunkRadiusUpdatedPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientBoundAttributeLayerSyncPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientBoundCloseFormPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientBoundControlSchemeSetPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientBoundDataDrivenUICloseScreenPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientBoundDataDrivenUIReloadPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientBoundDataDrivenUIShowScreenPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientBoundDataStorePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientBoundDebugRendererPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientBoundMapItemDataPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientBoundTextureShiftPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientBoundUpdateSoundDataPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientCacheBlobStatusPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientCacheMissResponsePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientCacheStatusPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ClientToServerHandshakePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CodeBuilderPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CodeBuilderSourcePacket(_) => {
                <<V1001 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CommandBlockUpdatePacket(_) => {
                <<V1001 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CommandOutputPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CommandRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CompletedUsingItemPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ContainerClosePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ContainerOpenPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ContainerRegistryCleanupPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ContainerSetDataPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CorrectPlayerMovePredictionPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CraftingDataPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CreatePhotoPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CreativeContentPacket(_) => {
                <<V1001 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::CurrentStructureFeaturePacket(_) => {
                <<V1001 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::DeathInfoPacket(_) => {
                <<V1001 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::DebugDrawerPacket(_) => {
                <<V1001 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::DebugInfoPacket(_) => {
                <<V1001 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::DimensionDataPacket(_) => {
                <<V1001 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::DisconnectPacket(_) => {
                <<V1001 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::EditorNetworkPacket(_) => {
                <<V1001 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::EduUriResourcePacket(_) => {
                <<V1001 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::EducationSettingsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::EmoteListPacket(_) => {
                <<V1001 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::EmotePacket(_) => {
                <<V1001 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::FeatureRegistryPacket(_) => {
                <<V1001 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::GameRulesChangedPacket(_) => {
                <<V1001 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::GameTestRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::GameTestResultsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::GraphicsParameterOverridePacket(_) => {
                <<V1001 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::GuiDataPickItemPacket(_) => {
                <<V1001 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::HurtArmorPacket(_) => {
                <<V1001 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::InteractPacket(_) => {
                <<V1001 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::InventoryContentPacket(_) => {
                <<V1001 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::InventorySlotPacket(_) => {
                <<V1001 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::InventoryTransactionPacket(_) => {
                <<V1001 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ItemComponentPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ItemStackRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ItemStackResponsePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::JigsawStructureDataPacket(_) => {
                <<V1001 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::LabTablePacket(_) => {
                <<V1001 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::LecternUpdatePacket(_) => {
                <<V1001 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::LegacyTelemetryEventPacket(_) => {
                <<V1001 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::LessonProgressPacket(_) => {
                <<V1001 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::LevelChunkPacket(_) => {
                <<V1001 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::LevelEventGenericPacket(_) => {
                <<V1001 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::LevelEventPacket(_) => {
                <<V1001 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::LevelSoundEventPacket(_) => {
                <<V1001 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::LocatorBarPacket(_) => {
                <<V1001 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::LoginPacket(_) => {
                <<V1001 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::MapCreateLockedCopyPacket(_) => {
                <<V1001 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::MapInfoRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::MobArmorEquipmentPacket(_) => {
                <<V1001 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::MobEffectPacket(_) => {
                <<V1001 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::MobEquipmentPacket(_) => {
                <<V1001 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ModalFormRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ModalFormResponsePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::MotionPredictionHintsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::MoveActorAbsolutePacket(_) => {
                <<V1001 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::MoveActorDeltaPacket(_) => {
                <<V1001 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::MovePlayerPacket(_) => {
                <<V1001 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::MovementEffectPacket(_) => {
                <<V1001 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::MovementPredictionSyncPacket(_) => {
                <<V1001 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::MultiplayerSettingsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::NetworkChunkPublisherUpdatePacket(_) => {
                <<V1001 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::NetworkSettingsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::NetworkStackLatencyPacket(_) => {
                <<V1001 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::NpcDialoguePacket(_) => {
                <<V1001 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::NpcRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::OnScreenTextureAnimationPacket(_) => {
                <<V1001 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::OpenSignPacket(_) => {
                <<V1001 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PacketViolationWarningPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PartyChangedPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PartyDestinationCookieResponsePacket(_) => {
                <<V1001 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PhotoTransferPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlaySoundPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayStatusPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerActionPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerArmorDamagePacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerAuthInputPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerEnchantOptionsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerFogPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerHotbarPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerListPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerLocationPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerSkinPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerStartItemCooldownPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerToggleCrafterSlotRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerUpdateEntityOverridesPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PlayerVideoCapturePacket(_) => {
                <<V1001 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PositionTrackingDBClientRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PositionTrackingDBServerBroadcastPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::PurchaseReceiptPacket(_) => {
                <<V1001 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::RefreshEntitlementsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::RemoveActorPacket(_) => {
                <<V1001 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::RemoveObjectivePacket(_) => {
                <<V1001 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::RemoveVolumeEntityPacket(_) => {
                <<V1001 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::RequestAbilityPacket(_) => {
                <<V1001 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::RequestChunkRadiusPacket(_) => {
                <<V1001 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::RequestNetworkSettingsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::RequestPermissionsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ResourcePackChunkDataPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ResourcePackChunkRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ResourcePackClientResponsePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ResourcePackDataInfoPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ResourcePackStackPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ResourcePacksInfoPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ResourcePacksReadyForValidationPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::RespawnPacket(_) => {
                <<V1001 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ScriptMessagePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SendPartyDestinationCookiePacket(_) => {
                <<V1001 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ServerBoundDataDrivenClosedPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ServerBoundDataStorePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ServerBoundDiagnosticsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ServerBoundLoadingScreenPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ServerBoundPackSettingChangePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ServerPlayerPostMovePositionPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ServerPresenceInfoPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ServerSettingsRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ServerSettingsResponsePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ServerStatsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ServerStoreInfoPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ServerToClientHandshakePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetActorDataPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetActorLinkPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetActorMotionPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetCommandsEnabledPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetDefaultGameTypePacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetDifficultyPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetDisplayObjectivePacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetHealthPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetHudPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetLastHurtByPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetLocalPlayerAsInitializedPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetPlayerGameTypePacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetPlayerInventoryOptionsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetScorePacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetScoreboardIdentityPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetSpawnPositionPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetTimePacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SetTitlePacket(_) => {
                <<V1001 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SettingsCommandPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ShowCreditsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ShowProfilePacket(_) => {
                <<V1001 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ShowStoreOfferPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SimpleEventPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SimulationTypePacket(_) => {
                <<V1001 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SpawnExperienceOrbPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SpawnParticleEffectPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::StartGamePacket(_) => {
                <<V1001 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::StopSoundPacket(_) => {
                <<V1001 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::StructureBlockUpdatePacket(_) => {
                <<V1001 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::StructureDataRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::StructureDataResponsePacket(_) => {
                <<V1001 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SubChunkPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SubChunkRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SubClientLoginPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SyncActorPropertyPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::SyncWorldClocksPacket(_) => {
                <<V1001 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::TakeItemActorPacket(_) => {
                <<V1001 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::TextPacket(_) => {
                <<V1001 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::TickingAreaLoadStatusPacket(_) => {
                <<V1001 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::ToastRequestPacket(_) => {
                <<V1001 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::TransferPlayerPacket(_) => {
                <<V1001 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::TrimDataPacket(_) => {
                <<V1001 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UnlockedRecipesPacket(_) => {
                <<V1001 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UpdateAbilitiesPacket(_) => {
                <<V1001 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UpdateAdventureSettingsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UpdateAttributesPacket(_) => {
                <<V1001 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UpdateBlockPacket(_) => {
                <<V1001 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UpdateBlockSyncedPacket(_) => {
                <<V1001 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UpdateClientInputLocksPacket(_) => {
                <<V1001 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UpdateClientOptionsPacket(_) => {
                <<V1001 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UpdateEquipPacket(_) => {
                <<V1001 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UpdatePlayerGameTypePacket(_) => {
                <<V1001 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UpdateSoftEnumPacket(_) => {
                <<V1001 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UpdateSubChunkBlocksPacket(_) => {
                <<V1001 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::UpdateTradePacket(_) => {
                <<V1001 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::VoxelShapesPacket(_) => {
                <<V1001 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::Packet>::ID
            }
            V1001::Unknown(pk) => pk.id,
        }
    }
}
impl ProtoVersionPackets for V1001 {
    type ActorEventPacket = nexus_protocol_v975::packets::ActorEventPacket<Self>;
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
    type AnimatePacket = nexus_protocol_v898::packets::AnimatePacket<Self>;
    type AnvilDamagePacket = nexus_protocol_v662::packets::AnvilDamagePacket<Self>;
    type AutomationClientConnectPacket =
        nexus_protocol_v662::packets::AutomationClientConnectPacket<Self>;
    type AvailableActorIdentifiersPacket =
        nexus_protocol_v662::packets::AvailableActorIdentifiersPacket;
    type AvailableCommandsPacket = nexus_protocol_v898::packets::AvailableCommandsPacket;
    type AwardAchievementPacket = nexus_protocol_v685::packets::AwardAchievementPacket;
    type BiomeDefinitionListPacket =
        nexus_protocol_v800::packets::BiomeDefinitionListPacket<Self>;
    type BlockActorDataPacket = nexus_protocol_v662::packets::BlockActorDataPacket<Self>;
    type BlockEventPacket = nexus_protocol_v662::packets::BlockEventPacket<Self>;
    type BlockPickRequestPacket =
        nexus_protocol_v662::packets::BlockPickRequestPacket<Self>;
    type BookEditPacket = nexus_protocol_v924::packets::BookEditPacket<Self>;
    type BossEventPacket = crate::packets::BossEventPacket<Self>;
    type CameraAimAssistActorPriorityPacket =
        nexus_protocol_v924::packets::CameraAimAssistActorPriorityPacket;
    type CameraAimAssistInstructionPacket =
        nexus_protocol_v776::packets::CameraAimAssistInstructionPacket<Self>;
    type CameraAimAssistPacket = nexus_protocol_v827::packets::CameraAimAssistPacket<Self>;
    type CameraAimAssistPresetsPacket =
        nexus_protocol_v800::packets::CameraAimAssistPresetsPacket<Self>;
    type CameraInstructionPacket =
        nexus_protocol_v924::packets::CameraInstructionPacket<Self>;
    type CameraPacket = nexus_protocol_v662::packets::CameraPacket<Self>;
    type CameraPresetsPacket = nexus_protocol_v662::packets::CameraPresetsPacket<Self>;
    type CameraShakePacket = nexus_protocol_v662::packets::CameraShakePacket<Self>;
    type CameraSplinePacket = nexus_protocol_v924::packets::CameraSplinePacket<Self>;
    type ChangeDimensionPacket = nexus_protocol_v712::packets::ChangeDimensionPacket;
    type ChangeMobPropertyPacket =
        nexus_protocol_v662::packets::ChangeMobPropertyPacket<Self>;
    type ChatPacket = ();
    type ChunkRadiusUpdatedPacket = nexus_protocol_v662::packets::ChunkRadiusUpdatedPacket;
    type ClientBoundAttributeLayerSyncPacket = crate::packets::ClientBoundAttributeLayerSyncPacket;
    type ClientBoundCloseFormPacket =
        nexus_protocol_v686::packets::ClientBoundCloseFormPacket;
    type ClientBoundControlSchemeSetPacket =
        nexus_protocol_v800::packets::ClientBoundControlSchemeSetPacket<Self>;
    type ClientBoundDataDrivenUICloseAllScreensPacket = ();
    type ClientBoundDataDrivenUICloseScreenPacket =
        nexus_protocol_v944::packets::ClientBoundDataDrivenUICloseScreenPacket;
    type ClientBoundDataDrivenUIReloadPacket =
        nexus_protocol_v924::packets::ClientBoundDataDrivenUIReloadPacket;
    type ClientBoundDataDrivenUIShowScreenPacket =
        nexus_protocol_v944::packets::ClientBoundDataDrivenUIShowScreenPacket;
    type ClientBoundDataStorePacket =
        nexus_protocol_v924::packets::ClientBoundDataStorePacket;
    type ClientBoundDebugRendererPacket =
        nexus_protocol_v671::packets::ClientBoundDebugRendererPacket;
    type ClientBoundMapItemDataPacket =
        nexus_protocol_v662::packets::ClientBoundMapItemDataPacket<Self>;
    type ClientBoundMatchmakingStatePacket = ();
    type ClientBoundMusicPlaybackFailurePacket = ();
    type ClientBoundOnlineMusicPlaybackResponsePacket = ();
    type ClientBoundPlayAudioContentPacket = ();
    type ClientBoundStonecutterSetRecipePacket = ();
    type ClientBoundTextureShiftPacket =
        nexus_protocol_v924::packets::ClientBoundTextureShiftPacket;
    type ClientBoundUpdateSoundDataPacket = crate::packets::ClientBoundUpdateSoundDataPacket;
    type ClientCacheBlobStatusPacket = crate::packets::ClientCacheBlobStatusPacket;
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
    type CommandOutputPacket = nexus_protocol_v898::packets::CommandOutputPacket<Self>;
    type CommandRequestPacket = nexus_protocol_v898::packets::CommandRequestPacket<Self>;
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
    type GraphicsParameterOverridePacket = crate::packets::GraphicsParameterOverridePacket;
    type GuiDataPickItemPacket = nexus_protocol_v662::packets::GuiDataPickItemPacket;
    type HurtArmorPacket = nexus_protocol_v662::packets::HurtArmorPacket;
    type InteractPacket = nexus_protocol_v898::packets::InteractPacket<Self>;
    type InventoryContentPacket = crate::packets::InventoryContentPacket<Self>;
    type InventorySlotPacket = nexus_protocol_v975::packets::InventorySlotPacket<Self>;
    type InventoryTransactionPacket = crate::packets::InventoryTransactionPacket<Self>;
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
        nexus_protocol_v898::packets::LegacyTelemetryEventPacket<Self>;
    type LessonProgressPacket = nexus_protocol_v662::packets::LessonProgressPacket<Self>;
    type LevelChunkPacket = nexus_protocol_v662::packets::LevelChunkPacket<Self>;
    type LevelEventGenericPacket =
        nexus_protocol_v662::packets::LevelEventGenericPacket<Self>;
    type LevelEventPacket = nexus_protocol_v662::packets::LevelEventPacket;
    type LevelSoundEventPacket = crate::packets::LevelSoundEventPacket;
    type LevelSoundEventV1Packet = ();
    type LevelSoundEventV2Packet = ();
    type LocatorBarPacket = nexus_protocol_v975::packets::LocatorBarPacket;
    type LoginPacket = nexus_protocol_v662::packets::LoginPacket;
    type MapCreateLockedCopyPacket =
        nexus_protocol_v662::packets::MapCreateLockedCopyPacket<Self>;
    type MapInfoRequestPacket = nexus_protocol_v662::packets::MapInfoRequestPacket<Self>;
    type MobArmorEquipmentPacket = crate::packets::MobArmorEquipmentPacket<Self>;
    type MobEffectPacket = nexus_protocol_v898::packets::MobEffectPacket<Self>;
    type MobEquipmentPacket = nexus_protocol_v975::packets::MobEquipmentPacket<Self>;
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
        nexus_protocol_v975::packets::MovementPredictionSyncPacket<Self>;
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
    type PartyChangedPacket = nexus_protocol_v975::packets::PartyChangedPacket;
    type PartyDestinationCookieResponsePacket =
        crate::packets::PartyDestinationCookieResponsePacket;
    type PassengerJumpPacket = ();
    type PhotoTransferPacket = nexus_protocol_v662::packets::PhotoTransferPacket<Self>;
    type PlaySoundPacket = nexus_protocol_v975::packets::PlaySoundPacket<Self>;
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
    type ResourcePackStackPacket =
        nexus_protocol_v898::packets::ResourcePackStackPacket<Self>;
    type ResourcePacksInfoPacket = nexus_protocol_v818::packets::ResourcePacksInfoPacket;
    type ResourcePacksReadyForValidationPacket =
        nexus_protocol_v944::packets::ResourcePacksReadyForValidationPacket;
    type RespawnPacket = nexus_protocol_v662::packets::RespawnPacket<Self>;
    type ScriptMessagePacket = nexus_protocol_v662::packets::ScriptMessagePacket;
    type SendPartyDestinationCookiePacket = crate::packets::SendPartyDestinationCookiePacket;
    type ServerBoundCursorItemDragPacket = ();
    type ServerBoundDataDrivenClosedPacket =
        nexus_protocol_v944::packets::ServerBoundDataDrivenClosedPacket;
    type ServerBoundDataStorePacket =
        nexus_protocol_v924::packets::ServerBoundDataStorePacket;
    type ServerBoundDiagnosticsPacket = crate::packets::ServerBoundDiagnosticsPacket;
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
    type ServerPresenceInfoPacket = crate::packets::ServerPresenceInfoPacket;
    type ServerSettingsRequestPacket =
        nexus_protocol_v662::packets::ServerSettingsRequestPacket;
    type ServerSettingsResponsePacket =
        nexus_protocol_v662::packets::ServerSettingsResponsePacket;
    type ServerStatsPacket = nexus_protocol_v662::packets::ServerStatsPacket;
    type ServerStoreInfoPacket = nexus_protocol_v975::packets::ServerStoreInfoPacket;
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
    type SubChunkRequestPacket = crate::packets::SubChunkRequestPacket<Self>;
    type SubClientLoginPacket = nexus_protocol_v662::packets::SubClientLoginPacket;
    type SyncActorPropertyPacket = nexus_protocol_v662::packets::SyncActorPropertyPacket;
    type SyncWorldClocksPacket = nexus_protocol_v944::packets::SyncWorldClocksPacket;
    type TakeItemActorPacket = nexus_protocol_v662::packets::TakeItemActorPacket<Self>;
    type TextPacket = nexus_protocol_v898::packets::TextPacket<Self>;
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
        nexus_protocol_v944::packets::UpdateClientInputLocksPacket;
    type UpdateClientOptionsPacket =
        nexus_protocol_v975::packets::UpdateClientOptionsPacket;
    type UpdateEquipPacket = nexus_protocol_v662::packets::UpdateEquipPacket<Self>;
    type UpdatePlayerGameTypePacket =
        nexus_protocol_v671::packets::UpdatePlayerGameTypePacket<Self>;
    type UpdateSoftEnumPacket = nexus_protocol_v662::packets::UpdateSoftEnumPacket<Self>;
    type UpdateSubChunkBlocksPacket =
        nexus_protocol_v662::packets::UpdateSubChunkBlocksPacket<Self>;
    type UpdateTradePacket = nexus_protocol_v662::packets::UpdateTradePacket<Self>;
    type VirtualContainerClosePacket = ();
    type VirtualContainerOpenPacket = ();
    type VoxelShapesPacket = nexus_protocol_v944::packets::VoxelShapesPacket;
}
impl ProtoVersionTypes for V1001 {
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
        nexus_protocol_v975::types::BiomeDefinitionChunkGenData<Self>;
    type BiomeElementData = nexus_protocol_v800::types::BiomeElementData<Self>;
    type BiomeLegacyWorldGenRulesData =
        nexus_protocol_v800::types::BiomeLegacyWorldGenRulesData<Self>;
    type BiomeMesaSurfaceData = nexus_protocol_v800::types::BiomeMesaSurfaceData;
    type BiomeMountainParamsData = nexus_protocol_v800::types::BiomeMountainParamsData;
    type BiomeMultinoiseGenRulesData =
        nexus_protocol_v800::types::BiomeMultinoiseGenRulesData;
    type BiomeNoiseGradientSurfaceData = crate::types::BiomeNoiseGradientSurfaceData;
    type BiomeOverworldGenRulesData =
        nexus_protocol_v800::types::BiomeOverworldGenRulesData<Self>;
    type BiomeReplacementData = nexus_protocol_v859::types::BiomeReplacementData;
    type BiomeScatterParamData = nexus_protocol_v800::types::BiomeScatterParamData<Self>;
    type BiomeSurfaceBuilderData =
        nexus_protocol_v975::types::BiomeSurfaceBuilderData<Self>;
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
        nexus_protocol_v924::types::CameraAimAssistCategory<Self>;
    type CameraAimAssistItemSettings =
        nexus_protocol_v766::types::CameraAimAssistItemSettings;
    type CameraAimAssistPreset = nexus_protocol_v766::types::CameraAimAssistPreset;
    type CameraAimAssistPresetDefinition =
        nexus_protocol_v924::types::CameraAimAssistPresetDefinition<Self>;
    type CameraAimAssistPriority = nexus_protocol_v766::types::CameraAimAssistPriority;
    type CameraPreset = nexus_protocol_v818::types::CameraPreset<Self>;
    type CameraPresets = nexus_protocol_v662::types::CameraPresets<Self>;
    type CameraSplineInstruction =
        nexus_protocol_v944::types::CameraSplineInstruction<Self>;
    type ChunkPos = nexus_protocol_v662::types::ChunkPos;
    type Color = nexus_protocol_v800::types::Color;
    type CommandOriginData = nexus_protocol_v898::types::CommandOriginData<Self>;
    type ContainerMixDataEntry = nexus_protocol_v662::types::ContainerMixDataEntry;
    type CraftingDataEntry = nexus_protocol_v662::types::CraftingDataEntry<Self>;
    type CraftingRecipeIngredient = ();
    type DataItem = nexus_protocol_v662::types::DataItem<Self>;
    type DebugShape = crate::types::DebugShape<Self>;
    type DimensionDefinitionGroup = nexus_protocol_v975::types::DimensionDefinitionGroup;
    type EduSharedUriResource = nexus_protocol_v662::types::EduSharedUriResource;
    type EducationLevelSettings = nexus_protocol_v662::types::EducationLevelSettings;
    type EntityNetID = nexus_protocol_v662::types::EntityNetID;
    type Experiments = nexus_protocol_v662::types::Experiments;
    type FullContainerName = nexus_protocol_v729::types::FullContainerName<Self>;
    type GameRulesChangedPacketData =
        nexus_protocol_v844::types::GameRulesChangedPacketData;
    type GatheringsConfig = nexus_protocol_v924::types::GatheringsConfig;
    type InventoryAction = crate::types::InventoryAction<Self>;
    type InventorySource = crate::types::InventorySource;
    type InventoryTransaction = nexus_protocol_v662::types::InventoryTransaction<Self>;
    type ItemData = nexus_protocol_v662::types::ItemData;
    type ItemEnchants = nexus_protocol_v662::types::ItemEnchants<Self>;
    type ItemReleaseTransactionData = crate::types::ItemReleaseTransactionData<Self>;
    type ItemStackRequestNetworkItemInstanceDescriptor = ();
    type ItemStackRequestSlotInfo =
        nexus_protocol_v712::types::ItemStackRequestSlotInfo<Self>;
    type ItemStackResponseContainerInfo =
        nexus_protocol_v712::types::ItemStackResponseContainerInfo<Self>;
    type ItemStackResponseInfo = nexus_protocol_v662::types::ItemStackResponseInfo<Self>;
    type ItemStackResponseSlotInfo = nexus_protocol_v766::types::ItemStackResponseSlotInfo;
    type ItemUseOnEntityTransactionData = crate::types::ItemUseOnEntityTransactionData<Self>;
    type ItemUseTransactionData = crate::types::ItemUseTransactionData<Self>;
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
    type NetworkBlockPosition = nexus_protocol_v944::types::NetworkBlockPosition;
    type NetworkItemInstanceDescriptor =
        nexus_protocol_v662::types::NetworkItemInstanceDescriptor;
    type NetworkItemStackDescriptor =
        nexus_protocol_v662::types::NetworkItemStackDescriptor;
    type NetworkItemStackDescriptorV2 =
        nexus_protocol_v975::types::NetworkItemStackDescriptorV2;
    type NetworkPermissions = nexus_protocol_v662::types::NetworkPermissions;
    type PackedItemUseLegacyInventoryTransaction =
        crate::types::PackedItemUseLegacyInventoryTransaction<Self>;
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
impl ProtoVersionEnums for V1001 {
    type AbilitiesIndex = nexus_protocol_v776::enums::AbilitiesIndex;
    type ActorBlockSyncMessageID = nexus_protocol_v662::enums::ActorBlockSyncMessageID;
    type ActorDamageCause = nexus_protocol_v662::enums::ActorDamageCause;
    type ActorDataIDs = nexus_protocol_v924::enums::ActorDataIDs;
    type ActorEvent = nexus_protocol_v975::enums::ActorEvent;
    type ActorFlags = nexus_protocol_v975::enums::ActorFlags;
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
    type BookEditAction = nexus_protocol_v924::enums::BookEditAction;
    type BossEventUpdateType = nexus_protocol_v776::enums::BossEventUpdateType<Self>;
    type BuildPlatform = nexus_protocol_v662::enums::BuildPlatform;
    type CameraAimAssistOperation = nexus_protocol_v776::enums::CameraAimAssistOperation;
    type CameraShakeAction = nexus_protocol_v662::enums::CameraShakeAction;
    type CameraShakeType = nexus_protocol_v662::enums::CameraShakeType;
    type CameraSplineEaseType = nexus_protocol_v924::enums::CameraSplineEaseType;
    type CameraSplineType = nexus_protocol_v859::enums::CameraSplineType;
    type ChatRestrictionLevel = nexus_protocol_v662::enums::ChatRestrictionLevel;
    type CodeBuilderCodeStatus = nexus_protocol_v685::enums::CodeBuilderCodeStatus;
    type CodeBuilderStorageCategory =
        nexus_protocol_v662::enums::CodeBuilderStorageCategory;
    type CodeBuilderStorageOperation =
        nexus_protocol_v662::enums::CodeBuilderStorageOperation;
    type CommandBlockMode = nexus_protocol_v662::enums::CommandBlockMode;
    type CommandOriginType = nexus_protocol_v898::enums::CommandOriginType;
    type CommandOutputType = nexus_protocol_v898::enums::CommandOutputType;
    type CommandParameterOption = nexus_protocol_v662::enums::CommandParameterOption;
    type CommandPermissionLevel = nexus_protocol_v662::enums::CommandPermissionLevel;
    type ComplexInventoryTransactionType =
        nexus_protocol_v662::enums::ComplexInventoryTransactionType;
    type ConnectionFailReason = crate::enums::ConnectionFailReason;
    type ContainerEnumName = nexus_protocol_v944::enums::ContainerEnumName;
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
    type MovementEffectType = crate::enums::MovementEffectType;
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
    type ParticleType = nexus_protocol_v944::enums::ParticleType;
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
    type TextPacketType = nexus_protocol_v924::enums::TextPacketType;
    type TextProcessingEventOrigin = nexus_protocol_v662::enums::TextProcessingEventOrigin;
    type UIProfile = nexus_protocol_v662::enums::UIProfile;
}
impl ProtoVersion for V1001 {
    const PROTOCOL_VERSION: u32 = 1001u32;
    const PROTOCOL_BRANCH: &str = "r/26_u3";
    const GAME_VERSION: &str = "1.26.30";
    const RAKNET_VERSION: u8 = 11u8;
}
#[cfg(feature = "packet-dyn")]
impl AsRef<dyn nexus_protocol_codec::PacketDyn> for V1001 {
    fn as_ref(&self) -> &dyn nexus_protocol_codec::PacketDyn {
        match self {
            V1001::ActorEventPacket(pk) => pk.as_ref(),
            V1001::ActorPickRequestPacket(pk) => pk.as_ref(),
            V1001::AddActorPacket(pk) => pk.as_ref(),
            V1001::AddBehaviourTreePacket(pk) => pk.as_ref(),
            V1001::AddItemActorPacket(pk) => pk.as_ref(),
            V1001::AddPaintingPacket(pk) => pk.as_ref(),
            V1001::AddPlayerPacket(pk) => pk.as_ref(),
            V1001::AddVolumeEntityPacket(pk) => pk.as_ref(),
            V1001::AgentActionEventPacket(pk) => pk.as_ref(),
            V1001::AgentAnimationPacket(pk) => pk.as_ref(),
            V1001::AnimateEntityPacket(pk) => pk.as_ref(),
            V1001::AnimatePacket(pk) => pk.as_ref(),
            V1001::AnvilDamagePacket(pk) => pk.as_ref(),
            V1001::AutomationClientConnectPacket(pk) => pk.as_ref(),
            V1001::AvailableActorIdentifiersPacket(pk) => pk.as_ref(),
            V1001::AvailableCommandsPacket(pk) => pk.as_ref(),
            V1001::AwardAchievementPacket(pk) => pk.as_ref(),
            V1001::BiomeDefinitionListPacket(pk) => pk.as_ref(),
            V1001::BlockActorDataPacket(pk) => pk.as_ref(),
            V1001::BlockEventPacket(pk) => pk.as_ref(),
            V1001::BlockPickRequestPacket(pk) => pk.as_ref(),
            V1001::BookEditPacket(pk) => pk.as_ref(),
            V1001::BossEventPacket(pk) => pk.as_ref(),
            V1001::CameraAimAssistActorPriorityPacket(pk) => pk.as_ref(),
            V1001::CameraAimAssistInstructionPacket(pk) => pk.as_ref(),
            V1001::CameraAimAssistPacket(pk) => pk.as_ref(),
            V1001::CameraAimAssistPresetsPacket(pk) => pk.as_ref(),
            V1001::CameraInstructionPacket(pk) => pk.as_ref(),
            V1001::CameraPacket(pk) => pk.as_ref(),
            V1001::CameraPresetsPacket(pk) => pk.as_ref(),
            V1001::CameraShakePacket(pk) => pk.as_ref(),
            V1001::CameraSplinePacket(pk) => pk.as_ref(),
            V1001::ChangeDimensionPacket(pk) => pk.as_ref(),
            V1001::ChangeMobPropertyPacket(pk) => pk.as_ref(),
            V1001::ChunkRadiusUpdatedPacket(pk) => pk.as_ref(),
            V1001::ClientBoundAttributeLayerSyncPacket(pk) => pk.as_ref(),
            V1001::ClientBoundCloseFormPacket(pk) => pk.as_ref(),
            V1001::ClientBoundControlSchemeSetPacket(pk) => pk.as_ref(),
            V1001::ClientBoundDataDrivenUICloseScreenPacket(pk) => pk.as_ref(),
            V1001::ClientBoundDataDrivenUIReloadPacket(pk) => pk.as_ref(),
            V1001::ClientBoundDataDrivenUIShowScreenPacket(pk) => pk.as_ref(),
            V1001::ClientBoundDataStorePacket(pk) => pk.as_ref(),
            V1001::ClientBoundDebugRendererPacket(pk) => pk.as_ref(),
            V1001::ClientBoundMapItemDataPacket(pk) => pk.as_ref(),
            V1001::ClientBoundTextureShiftPacket(pk) => pk.as_ref(),
            V1001::ClientBoundUpdateSoundDataPacket(pk) => pk.as_ref(),
            V1001::ClientCacheBlobStatusPacket(pk) => pk.as_ref(),
            V1001::ClientCacheMissResponsePacket(pk) => pk.as_ref(),
            V1001::ClientCacheStatusPacket(pk) => pk.as_ref(),
            V1001::ClientToServerHandshakePacket(pk) => pk.as_ref(),
            V1001::CodeBuilderPacket(pk) => pk.as_ref(),
            V1001::CodeBuilderSourcePacket(pk) => pk.as_ref(),
            V1001::CommandBlockUpdatePacket(pk) => pk.as_ref(),
            V1001::CommandOutputPacket(pk) => pk.as_ref(),
            V1001::CommandRequestPacket(pk) => pk.as_ref(),
            V1001::CompletedUsingItemPacket(pk) => pk.as_ref(),
            V1001::ContainerClosePacket(pk) => pk.as_ref(),
            V1001::ContainerOpenPacket(pk) => pk.as_ref(),
            V1001::ContainerRegistryCleanupPacket(pk) => pk.as_ref(),
            V1001::ContainerSetDataPacket(pk) => pk.as_ref(),
            V1001::CorrectPlayerMovePredictionPacket(pk) => pk.as_ref(),
            V1001::CraftingDataPacket(pk) => pk.as_ref(),
            V1001::CreatePhotoPacket(pk) => pk.as_ref(),
            V1001::CreativeContentPacket(pk) => pk.as_ref(),
            V1001::CurrentStructureFeaturePacket(pk) => pk.as_ref(),
            V1001::DeathInfoPacket(pk) => pk.as_ref(),
            V1001::DebugDrawerPacket(pk) => pk.as_ref(),
            V1001::DebugInfoPacket(pk) => pk.as_ref(),
            V1001::DimensionDataPacket(pk) => pk.as_ref(),
            V1001::DisconnectPacket(pk) => pk.as_ref(),
            V1001::EditorNetworkPacket(pk) => pk.as_ref(),
            V1001::EduUriResourcePacket(pk) => pk.as_ref(),
            V1001::EducationSettingsPacket(pk) => pk.as_ref(),
            V1001::EmoteListPacket(pk) => pk.as_ref(),
            V1001::EmotePacket(pk) => pk.as_ref(),
            V1001::FeatureRegistryPacket(pk) => pk.as_ref(),
            V1001::GameRulesChangedPacket(pk) => pk.as_ref(),
            V1001::GameTestRequestPacket(pk) => pk.as_ref(),
            V1001::GameTestResultsPacket(pk) => pk.as_ref(),
            V1001::GraphicsParameterOverridePacket(pk) => pk.as_ref(),
            V1001::GuiDataPickItemPacket(pk) => pk.as_ref(),
            V1001::HurtArmorPacket(pk) => pk.as_ref(),
            V1001::InteractPacket(pk) => pk.as_ref(),
            V1001::InventoryContentPacket(pk) => pk.as_ref(),
            V1001::InventorySlotPacket(pk) => pk.as_ref(),
            V1001::InventoryTransactionPacket(pk) => pk.as_ref(),
            V1001::ItemComponentPacket(pk) => pk.as_ref(),
            V1001::ItemStackRequestPacket(pk) => pk.as_ref(),
            V1001::ItemStackResponsePacket(pk) => pk.as_ref(),
            V1001::JigsawStructureDataPacket(pk) => pk.as_ref(),
            V1001::LabTablePacket(pk) => pk.as_ref(),
            V1001::LecternUpdatePacket(pk) => pk.as_ref(),
            V1001::LegacyTelemetryEventPacket(pk) => pk.as_ref(),
            V1001::LessonProgressPacket(pk) => pk.as_ref(),
            V1001::LevelChunkPacket(pk) => pk.as_ref(),
            V1001::LevelEventGenericPacket(pk) => pk.as_ref(),
            V1001::LevelEventPacket(pk) => pk.as_ref(),
            V1001::LevelSoundEventPacket(pk) => pk.as_ref(),
            V1001::LocatorBarPacket(pk) => pk.as_ref(),
            V1001::LoginPacket(pk) => pk.as_ref(),
            V1001::MapCreateLockedCopyPacket(pk) => pk.as_ref(),
            V1001::MapInfoRequestPacket(pk) => pk.as_ref(),
            V1001::MobArmorEquipmentPacket(pk) => pk.as_ref(),
            V1001::MobEffectPacket(pk) => pk.as_ref(),
            V1001::MobEquipmentPacket(pk) => pk.as_ref(),
            V1001::ModalFormRequestPacket(pk) => pk.as_ref(),
            V1001::ModalFormResponsePacket(pk) => pk.as_ref(),
            V1001::MotionPredictionHintsPacket(pk) => pk.as_ref(),
            V1001::MoveActorAbsolutePacket(pk) => pk.as_ref(),
            V1001::MoveActorDeltaPacket(pk) => pk.as_ref(),
            V1001::MovePlayerPacket(pk) => pk.as_ref(),
            V1001::MovementEffectPacket(pk) => pk.as_ref(),
            V1001::MovementPredictionSyncPacket(pk) => pk.as_ref(),
            V1001::MultiplayerSettingsPacket(pk) => pk.as_ref(),
            V1001::NetworkChunkPublisherUpdatePacket(pk) => pk.as_ref(),
            V1001::NetworkSettingsPacket(pk) => pk.as_ref(),
            V1001::NetworkStackLatencyPacket(pk) => pk.as_ref(),
            V1001::NpcDialoguePacket(pk) => pk.as_ref(),
            V1001::NpcRequestPacket(pk) => pk.as_ref(),
            V1001::OnScreenTextureAnimationPacket(pk) => pk.as_ref(),
            V1001::OpenSignPacket(pk) => pk.as_ref(),
            V1001::PacketViolationWarningPacket(pk) => pk.as_ref(),
            V1001::PartyChangedPacket(pk) => pk.as_ref(),
            V1001::PartyDestinationCookieResponsePacket(pk) => pk.as_ref(),
            V1001::PhotoTransferPacket(pk) => pk.as_ref(),
            V1001::PlaySoundPacket(pk) => pk.as_ref(),
            V1001::PlayStatusPacket(pk) => pk.as_ref(),
            V1001::PlayerActionPacket(pk) => pk.as_ref(),
            V1001::PlayerArmorDamagePacket(pk) => pk.as_ref(),
            V1001::PlayerAuthInputPacket(pk) => pk.as_ref(),
            V1001::PlayerEnchantOptionsPacket(pk) => pk.as_ref(),
            V1001::PlayerFogPacket(pk) => pk.as_ref(),
            V1001::PlayerHotbarPacket(pk) => pk.as_ref(),
            V1001::PlayerListPacket(pk) => pk.as_ref(),
            V1001::PlayerLocationPacket(pk) => pk.as_ref(),
            V1001::PlayerSkinPacket(pk) => pk.as_ref(),
            V1001::PlayerStartItemCooldownPacket(pk) => pk.as_ref(),
            V1001::PlayerToggleCrafterSlotRequestPacket(pk) => pk.as_ref(),
            V1001::PlayerUpdateEntityOverridesPacket(pk) => pk.as_ref(),
            V1001::PlayerVideoCapturePacket(pk) => pk.as_ref(),
            V1001::PositionTrackingDBClientRequestPacket(pk) => pk.as_ref(),
            V1001::PositionTrackingDBServerBroadcastPacket(pk) => pk.as_ref(),
            V1001::PurchaseReceiptPacket(pk) => pk.as_ref(),
            V1001::RefreshEntitlementsPacket(pk) => pk.as_ref(),
            V1001::RemoveActorPacket(pk) => pk.as_ref(),
            V1001::RemoveObjectivePacket(pk) => pk.as_ref(),
            V1001::RemoveVolumeEntityPacket(pk) => pk.as_ref(),
            V1001::RequestAbilityPacket(pk) => pk.as_ref(),
            V1001::RequestChunkRadiusPacket(pk) => pk.as_ref(),
            V1001::RequestNetworkSettingsPacket(pk) => pk.as_ref(),
            V1001::RequestPermissionsPacket(pk) => pk.as_ref(),
            V1001::ResourcePackChunkDataPacket(pk) => pk.as_ref(),
            V1001::ResourcePackChunkRequestPacket(pk) => pk.as_ref(),
            V1001::ResourcePackClientResponsePacket(pk) => pk.as_ref(),
            V1001::ResourcePackDataInfoPacket(pk) => pk.as_ref(),
            V1001::ResourcePackStackPacket(pk) => pk.as_ref(),
            V1001::ResourcePacksInfoPacket(pk) => pk.as_ref(),
            V1001::ResourcePacksReadyForValidationPacket(pk) => pk.as_ref(),
            V1001::RespawnPacket(pk) => pk.as_ref(),
            V1001::ScriptMessagePacket(pk) => pk.as_ref(),
            V1001::SendPartyDestinationCookiePacket(pk) => pk.as_ref(),
            V1001::ServerBoundDataDrivenClosedPacket(pk) => pk.as_ref(),
            V1001::ServerBoundDataStorePacket(pk) => pk.as_ref(),
            V1001::ServerBoundDiagnosticsPacket(pk) => pk.as_ref(),
            V1001::ServerBoundLoadingScreenPacket(pk) => pk.as_ref(),
            V1001::ServerBoundPackSettingChangePacket(pk) => pk.as_ref(),
            V1001::ServerPlayerPostMovePositionPacket(pk) => pk.as_ref(),
            V1001::ServerPresenceInfoPacket(pk) => pk.as_ref(),
            V1001::ServerSettingsRequestPacket(pk) => pk.as_ref(),
            V1001::ServerSettingsResponsePacket(pk) => pk.as_ref(),
            V1001::ServerStatsPacket(pk) => pk.as_ref(),
            V1001::ServerStoreInfoPacket(pk) => pk.as_ref(),
            V1001::ServerToClientHandshakePacket(pk) => pk.as_ref(),
            V1001::SetActorDataPacket(pk) => pk.as_ref(),
            V1001::SetActorLinkPacket(pk) => pk.as_ref(),
            V1001::SetActorMotionPacket(pk) => pk.as_ref(),
            V1001::SetCommandsEnabledPacket(pk) => pk.as_ref(),
            V1001::SetDefaultGameTypePacket(pk) => pk.as_ref(),
            V1001::SetDifficultyPacket(pk) => pk.as_ref(),
            V1001::SetDisplayObjectivePacket(pk) => pk.as_ref(),
            V1001::SetHealthPacket(pk) => pk.as_ref(),
            V1001::SetHudPacket(pk) => pk.as_ref(),
            V1001::SetLastHurtByPacket(pk) => pk.as_ref(),
            V1001::SetLocalPlayerAsInitializedPacket(pk) => pk.as_ref(),
            V1001::SetPlayerGameTypePacket(pk) => pk.as_ref(),
            V1001::SetPlayerInventoryOptionsPacket(pk) => pk.as_ref(),
            V1001::SetScorePacket(pk) => pk.as_ref(),
            V1001::SetScoreboardIdentityPacket(pk) => pk.as_ref(),
            V1001::SetSpawnPositionPacket(pk) => pk.as_ref(),
            V1001::SetTimePacket(pk) => pk.as_ref(),
            V1001::SetTitlePacket(pk) => pk.as_ref(),
            V1001::SettingsCommandPacket(pk) => pk.as_ref(),
            V1001::ShowCreditsPacket(pk) => pk.as_ref(),
            V1001::ShowProfilePacket(pk) => pk.as_ref(),
            V1001::ShowStoreOfferPacket(pk) => pk.as_ref(),
            V1001::SimpleEventPacket(pk) => pk.as_ref(),
            V1001::SimulationTypePacket(pk) => pk.as_ref(),
            V1001::SpawnExperienceOrbPacket(pk) => pk.as_ref(),
            V1001::SpawnParticleEffectPacket(pk) => pk.as_ref(),
            V1001::StartGamePacket(pk) => pk.as_ref(),
            V1001::StopSoundPacket(pk) => pk.as_ref(),
            V1001::StructureBlockUpdatePacket(pk) => pk.as_ref(),
            V1001::StructureDataRequestPacket(pk) => pk.as_ref(),
            V1001::StructureDataResponsePacket(pk) => pk.as_ref(),
            V1001::SubChunkPacket(pk) => pk.as_ref(),
            V1001::SubChunkRequestPacket(pk) => pk.as_ref(),
            V1001::SubClientLoginPacket(pk) => pk.as_ref(),
            V1001::SyncActorPropertyPacket(pk) => pk.as_ref(),
            V1001::SyncWorldClocksPacket(pk) => pk.as_ref(),
            V1001::TakeItemActorPacket(pk) => pk.as_ref(),
            V1001::TextPacket(pk) => pk.as_ref(),
            V1001::TickingAreaLoadStatusPacket(pk) => pk.as_ref(),
            V1001::ToastRequestPacket(pk) => pk.as_ref(),
            V1001::TransferPlayerPacket(pk) => pk.as_ref(),
            V1001::TrimDataPacket(pk) => pk.as_ref(),
            V1001::UnlockedRecipesPacket(pk) => pk.as_ref(),
            V1001::UpdateAbilitiesPacket(pk) => pk.as_ref(),
            V1001::UpdateAdventureSettingsPacket(pk) => pk.as_ref(),
            V1001::UpdateAttributesPacket(pk) => pk.as_ref(),
            V1001::UpdateBlockPacket(pk) => pk.as_ref(),
            V1001::UpdateBlockSyncedPacket(pk) => pk.as_ref(),
            V1001::UpdateClientInputLocksPacket(pk) => pk.as_ref(),
            V1001::UpdateClientOptionsPacket(pk) => pk.as_ref(),
            V1001::UpdateEquipPacket(pk) => pk.as_ref(),
            V1001::UpdatePlayerGameTypePacket(pk) => pk.as_ref(),
            V1001::UpdateSoftEnumPacket(pk) => pk.as_ref(),
            V1001::UpdateSubChunkBlocksPacket(pk) => pk.as_ref(),
            V1001::UpdateTradePacket(pk) => pk.as_ref(),
            V1001::VoxelShapesPacket(pk) => pk.as_ref(),
            V1001::Unknown(pk) => pk.as_ref(),
        }
    }
}
#[cfg(feature = "packet-dyn")]
impl From<V1001> for Box<dyn nexus_protocol_codec::PacketDyn> {
    fn from(val: V1001) -> Box<dyn nexus_protocol_codec::PacketDyn> {
        match val {
            V1001::ActorEventPacket(pk) => pk,
            V1001::ActorPickRequestPacket(pk) => pk,
            V1001::AddActorPacket(pk) => pk,
            V1001::AddBehaviourTreePacket(pk) => pk,
            V1001::AddItemActorPacket(pk) => pk,
            V1001::AddPaintingPacket(pk) => pk,
            V1001::AddPlayerPacket(pk) => pk,
            V1001::AddVolumeEntityPacket(pk) => pk,
            V1001::AgentActionEventPacket(pk) => pk,
            V1001::AgentAnimationPacket(pk) => pk,
            V1001::AnimateEntityPacket(pk) => pk,
            V1001::AnimatePacket(pk) => pk,
            V1001::AnvilDamagePacket(pk) => pk,
            V1001::AutomationClientConnectPacket(pk) => pk,
            V1001::AvailableActorIdentifiersPacket(pk) => pk,
            V1001::AvailableCommandsPacket(pk) => pk,
            V1001::AwardAchievementPacket(pk) => pk,
            V1001::BiomeDefinitionListPacket(pk) => pk,
            V1001::BlockActorDataPacket(pk) => pk,
            V1001::BlockEventPacket(pk) => pk,
            V1001::BlockPickRequestPacket(pk) => pk,
            V1001::BookEditPacket(pk) => pk,
            V1001::BossEventPacket(pk) => pk,
            V1001::CameraAimAssistActorPriorityPacket(pk) => pk,
            V1001::CameraAimAssistInstructionPacket(pk) => pk,
            V1001::CameraAimAssistPacket(pk) => pk,
            V1001::CameraAimAssistPresetsPacket(pk) => pk,
            V1001::CameraInstructionPacket(pk) => pk,
            V1001::CameraPacket(pk) => pk,
            V1001::CameraPresetsPacket(pk) => pk,
            V1001::CameraShakePacket(pk) => pk,
            V1001::CameraSplinePacket(pk) => pk,
            V1001::ChangeDimensionPacket(pk) => pk,
            V1001::ChangeMobPropertyPacket(pk) => pk,
            V1001::ChunkRadiusUpdatedPacket(pk) => pk,
            V1001::ClientBoundAttributeLayerSyncPacket(pk) => pk,
            V1001::ClientBoundCloseFormPacket(pk) => pk,
            V1001::ClientBoundControlSchemeSetPacket(pk) => pk,
            V1001::ClientBoundDataDrivenUICloseScreenPacket(pk) => pk,
            V1001::ClientBoundDataDrivenUIReloadPacket(pk) => pk,
            V1001::ClientBoundDataDrivenUIShowScreenPacket(pk) => pk,
            V1001::ClientBoundDataStorePacket(pk) => pk,
            V1001::ClientBoundDebugRendererPacket(pk) => pk,
            V1001::ClientBoundMapItemDataPacket(pk) => pk,
            V1001::ClientBoundTextureShiftPacket(pk) => pk,
            V1001::ClientBoundUpdateSoundDataPacket(pk) => pk,
            V1001::ClientCacheBlobStatusPacket(pk) => pk,
            V1001::ClientCacheMissResponsePacket(pk) => pk,
            V1001::ClientCacheStatusPacket(pk) => pk,
            V1001::ClientToServerHandshakePacket(pk) => pk,
            V1001::CodeBuilderPacket(pk) => pk,
            V1001::CodeBuilderSourcePacket(pk) => pk,
            V1001::CommandBlockUpdatePacket(pk) => pk,
            V1001::CommandOutputPacket(pk) => pk,
            V1001::CommandRequestPacket(pk) => pk,
            V1001::CompletedUsingItemPacket(pk) => pk,
            V1001::ContainerClosePacket(pk) => pk,
            V1001::ContainerOpenPacket(pk) => pk,
            V1001::ContainerRegistryCleanupPacket(pk) => pk,
            V1001::ContainerSetDataPacket(pk) => pk,
            V1001::CorrectPlayerMovePredictionPacket(pk) => pk,
            V1001::CraftingDataPacket(pk) => pk,
            V1001::CreatePhotoPacket(pk) => pk,
            V1001::CreativeContentPacket(pk) => pk,
            V1001::CurrentStructureFeaturePacket(pk) => pk,
            V1001::DeathInfoPacket(pk) => pk,
            V1001::DebugDrawerPacket(pk) => pk,
            V1001::DebugInfoPacket(pk) => pk,
            V1001::DimensionDataPacket(pk) => pk,
            V1001::DisconnectPacket(pk) => pk,
            V1001::EditorNetworkPacket(pk) => pk,
            V1001::EduUriResourcePacket(pk) => pk,
            V1001::EducationSettingsPacket(pk) => pk,
            V1001::EmoteListPacket(pk) => pk,
            V1001::EmotePacket(pk) => pk,
            V1001::FeatureRegistryPacket(pk) => pk,
            V1001::GameRulesChangedPacket(pk) => pk,
            V1001::GameTestRequestPacket(pk) => pk,
            V1001::GameTestResultsPacket(pk) => pk,
            V1001::GraphicsParameterOverridePacket(pk) => pk,
            V1001::GuiDataPickItemPacket(pk) => pk,
            V1001::HurtArmorPacket(pk) => pk,
            V1001::InteractPacket(pk) => pk,
            V1001::InventoryContentPacket(pk) => pk,
            V1001::InventorySlotPacket(pk) => pk,
            V1001::InventoryTransactionPacket(pk) => pk,
            V1001::ItemComponentPacket(pk) => pk,
            V1001::ItemStackRequestPacket(pk) => pk,
            V1001::ItemStackResponsePacket(pk) => pk,
            V1001::JigsawStructureDataPacket(pk) => pk,
            V1001::LabTablePacket(pk) => pk,
            V1001::LecternUpdatePacket(pk) => pk,
            V1001::LegacyTelemetryEventPacket(pk) => pk,
            V1001::LessonProgressPacket(pk) => pk,
            V1001::LevelChunkPacket(pk) => pk,
            V1001::LevelEventGenericPacket(pk) => pk,
            V1001::LevelEventPacket(pk) => pk,
            V1001::LevelSoundEventPacket(pk) => pk,
            V1001::LocatorBarPacket(pk) => pk,
            V1001::LoginPacket(pk) => pk,
            V1001::MapCreateLockedCopyPacket(pk) => pk,
            V1001::MapInfoRequestPacket(pk) => pk,
            V1001::MobArmorEquipmentPacket(pk) => pk,
            V1001::MobEffectPacket(pk) => pk,
            V1001::MobEquipmentPacket(pk) => pk,
            V1001::ModalFormRequestPacket(pk) => pk,
            V1001::ModalFormResponsePacket(pk) => pk,
            V1001::MotionPredictionHintsPacket(pk) => pk,
            V1001::MoveActorAbsolutePacket(pk) => pk,
            V1001::MoveActorDeltaPacket(pk) => pk,
            V1001::MovePlayerPacket(pk) => pk,
            V1001::MovementEffectPacket(pk) => pk,
            V1001::MovementPredictionSyncPacket(pk) => pk,
            V1001::MultiplayerSettingsPacket(pk) => pk,
            V1001::NetworkChunkPublisherUpdatePacket(pk) => pk,
            V1001::NetworkSettingsPacket(pk) => pk,
            V1001::NetworkStackLatencyPacket(pk) => pk,
            V1001::NpcDialoguePacket(pk) => pk,
            V1001::NpcRequestPacket(pk) => pk,
            V1001::OnScreenTextureAnimationPacket(pk) => pk,
            V1001::OpenSignPacket(pk) => pk,
            V1001::PacketViolationWarningPacket(pk) => pk,
            V1001::PartyChangedPacket(pk) => pk,
            V1001::PartyDestinationCookieResponsePacket(pk) => pk,
            V1001::PhotoTransferPacket(pk) => pk,
            V1001::PlaySoundPacket(pk) => pk,
            V1001::PlayStatusPacket(pk) => pk,
            V1001::PlayerActionPacket(pk) => pk,
            V1001::PlayerArmorDamagePacket(pk) => pk,
            V1001::PlayerAuthInputPacket(pk) => pk,
            V1001::PlayerEnchantOptionsPacket(pk) => pk,
            V1001::PlayerFogPacket(pk) => pk,
            V1001::PlayerHotbarPacket(pk) => pk,
            V1001::PlayerListPacket(pk) => pk,
            V1001::PlayerLocationPacket(pk) => pk,
            V1001::PlayerSkinPacket(pk) => pk,
            V1001::PlayerStartItemCooldownPacket(pk) => pk,
            V1001::PlayerToggleCrafterSlotRequestPacket(pk) => pk,
            V1001::PlayerUpdateEntityOverridesPacket(pk) => pk,
            V1001::PlayerVideoCapturePacket(pk) => pk,
            V1001::PositionTrackingDBClientRequestPacket(pk) => pk,
            V1001::PositionTrackingDBServerBroadcastPacket(pk) => pk,
            V1001::PurchaseReceiptPacket(pk) => pk,
            V1001::RefreshEntitlementsPacket(pk) => pk,
            V1001::RemoveActorPacket(pk) => pk,
            V1001::RemoveObjectivePacket(pk) => pk,
            V1001::RemoveVolumeEntityPacket(pk) => pk,
            V1001::RequestAbilityPacket(pk) => pk,
            V1001::RequestChunkRadiusPacket(pk) => pk,
            V1001::RequestNetworkSettingsPacket(pk) => pk,
            V1001::RequestPermissionsPacket(pk) => pk,
            V1001::ResourcePackChunkDataPacket(pk) => pk,
            V1001::ResourcePackChunkRequestPacket(pk) => pk,
            V1001::ResourcePackClientResponsePacket(pk) => pk,
            V1001::ResourcePackDataInfoPacket(pk) => pk,
            V1001::ResourcePackStackPacket(pk) => pk,
            V1001::ResourcePacksInfoPacket(pk) => pk,
            V1001::ResourcePacksReadyForValidationPacket(pk) => pk,
            V1001::RespawnPacket(pk) => pk,
            V1001::ScriptMessagePacket(pk) => pk,
            V1001::SendPartyDestinationCookiePacket(pk) => pk,
            V1001::ServerBoundDataDrivenClosedPacket(pk) => pk,
            V1001::ServerBoundDataStorePacket(pk) => pk,
            V1001::ServerBoundDiagnosticsPacket(pk) => pk,
            V1001::ServerBoundLoadingScreenPacket(pk) => pk,
            V1001::ServerBoundPackSettingChangePacket(pk) => pk,
            V1001::ServerPlayerPostMovePositionPacket(pk) => pk,
            V1001::ServerPresenceInfoPacket(pk) => pk,
            V1001::ServerSettingsRequestPacket(pk) => pk,
            V1001::ServerSettingsResponsePacket(pk) => pk,
            V1001::ServerStatsPacket(pk) => pk,
            V1001::ServerStoreInfoPacket(pk) => pk,
            V1001::ServerToClientHandshakePacket(pk) => pk,
            V1001::SetActorDataPacket(pk) => pk,
            V1001::SetActorLinkPacket(pk) => pk,
            V1001::SetActorMotionPacket(pk) => pk,
            V1001::SetCommandsEnabledPacket(pk) => pk,
            V1001::SetDefaultGameTypePacket(pk) => pk,
            V1001::SetDifficultyPacket(pk) => pk,
            V1001::SetDisplayObjectivePacket(pk) => pk,
            V1001::SetHealthPacket(pk) => pk,
            V1001::SetHudPacket(pk) => pk,
            V1001::SetLastHurtByPacket(pk) => pk,
            V1001::SetLocalPlayerAsInitializedPacket(pk) => pk,
            V1001::SetPlayerGameTypePacket(pk) => pk,
            V1001::SetPlayerInventoryOptionsPacket(pk) => pk,
            V1001::SetScorePacket(pk) => pk,
            V1001::SetScoreboardIdentityPacket(pk) => pk,
            V1001::SetSpawnPositionPacket(pk) => pk,
            V1001::SetTimePacket(pk) => pk,
            V1001::SetTitlePacket(pk) => pk,
            V1001::SettingsCommandPacket(pk) => pk,
            V1001::ShowCreditsPacket(pk) => pk,
            V1001::ShowProfilePacket(pk) => pk,
            V1001::ShowStoreOfferPacket(pk) => pk,
            V1001::SimpleEventPacket(pk) => pk,
            V1001::SimulationTypePacket(pk) => pk,
            V1001::SpawnExperienceOrbPacket(pk) => pk,
            V1001::SpawnParticleEffectPacket(pk) => pk,
            V1001::StartGamePacket(pk) => pk,
            V1001::StopSoundPacket(pk) => pk,
            V1001::StructureBlockUpdatePacket(pk) => pk,
            V1001::StructureDataRequestPacket(pk) => pk,
            V1001::StructureDataResponsePacket(pk) => pk,
            V1001::SubChunkPacket(pk) => pk,
            V1001::SubChunkRequestPacket(pk) => pk,
            V1001::SubClientLoginPacket(pk) => pk,
            V1001::SyncActorPropertyPacket(pk) => pk,
            V1001::SyncWorldClocksPacket(pk) => pk,
            V1001::TakeItemActorPacket(pk) => pk,
            V1001::TextPacket(pk) => pk,
            V1001::TickingAreaLoadStatusPacket(pk) => pk,
            V1001::ToastRequestPacket(pk) => pk,
            V1001::TransferPlayerPacket(pk) => pk,
            V1001::TrimDataPacket(pk) => pk,
            V1001::UnlockedRecipesPacket(pk) => pk,
            V1001::UpdateAbilitiesPacket(pk) => pk,
            V1001::UpdateAdventureSettingsPacket(pk) => pk,
            V1001::UpdateAttributesPacket(pk) => pk,
            V1001::UpdateBlockPacket(pk) => pk,
            V1001::UpdateBlockSyncedPacket(pk) => pk,
            V1001::UpdateClientInputLocksPacket(pk) => pk,
            V1001::UpdateClientOptionsPacket(pk) => pk,
            V1001::UpdateEquipPacket(pk) => pk,
            V1001::UpdatePlayerGameTypePacket(pk) => pk,
            V1001::UpdateSoftEnumPacket(pk) => pk,
            V1001::UpdateSubChunkBlocksPacket(pk) => pk,
            V1001::UpdateTradePacket(pk) => pk,
            V1001::VoxelShapesPacket(pk) => pk,
            V1001::Unknown(pk) => pk,
        }
    }
}
