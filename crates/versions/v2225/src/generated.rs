#![allow(unused, clippy::too_many_lines)]
use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_traits::ProtoVersionEnums;
use nexus_protocol_traits::ProtoVersionPackets;
use nexus_protocol_traits::ProtoVersionTypes;
#[derive(Clone, std::fmt::Debug)]
pub enum V2225 {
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
    ClientBoundMatchmakingStatePacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundMatchmakingStatePacket>,
    ),
    ClientBoundPlayAudioContentPacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundPlayAudioContentPacket>,
    ),
    ClientBoundStonecutterSetRecipePacket(
        Box<<Self as ProtoVersionPackets>::ClientBoundStonecutterSetRecipePacket>,
    ),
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
    RecordStartedPacket(Box<<Self as ProtoVersionPackets>::RecordStartedPacket>),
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
    ServerBoundCursorItemDragPacket(
        Box<<Self as ProtoVersionPackets>::ServerBoundCursorItemDragPacket>,
    ),
    ServerBoundDataDrivenClosedPacket(
        Box<<Self as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket>,
    ),
    ServerBoundDataStorePacket(Box<<Self as ProtoVersionPackets>::ServerBoundDataStorePacket>),
    ServerBoundDiagnosticsPacket(Box<<Self as ProtoVersionPackets>::ServerBoundDiagnosticsPacket>),
    ServerBoundLoadingScreenPacket(
        Box<<Self as ProtoVersionPackets>::ServerBoundLoadingScreenPacket>,
    ),
    ServerBoundMatchmakingCancelPacket(
        Box<<Self as ProtoVersionPackets>::ServerBoundMatchmakingCancelPacket>,
    ),
    ServerBoundPackSettingChangePacket(
        Box<<Self as ProtoVersionPackets>::ServerBoundPackSettingChangePacket>,
    ),
    ServerBoundRegisterAudioContentPacket(
        Box<<Self as ProtoVersionPackets>::ServerBoundRegisterAudioContentPacket>,
    ),
    ServerBoundStonecutterSetRecipePacket(
        Box<<Self as ProtoVersionPackets>::ServerBoundStonecutterSetRecipePacket>,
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
    SetPassengerOfBlockPacket(Box<<Self as ProtoVersionPackets>::SetPassengerOfBlockPacket>),
    SetPlayerFurnaceOptionsPacket(
        Box<<Self as ProtoVersionPackets>::SetPlayerFurnaceOptionsPacket>,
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
impl nexus_protocol_codec::Packets for V2225 {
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
            V2225::ActorEventPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ActorPickRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorPickRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AddActorPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddActorPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AddBehaviourTreePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddBehaviourTreePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AddItemActorPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddItemActorPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AddPaintingPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPaintingPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AddPlayerPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPlayerPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AddVolumeEntityPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddVolumeEntityPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AgentActionEventPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentActionEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AgentAnimationPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentAnimationPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AnimateEntityPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimateEntityPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AnimatePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimatePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AnvilDamagePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnvilDamagePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AutomationClientConnectPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AutomationClientConnectPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AvailableActorIdentifiersPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableActorIdentifiersPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AvailableCommandsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableCommandsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::AwardAchievementPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AwardAchievementPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::BiomeDefinitionListPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BiomeDefinitionListPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::BlockActorDataPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockActorDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::BlockEventPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::BlockPickRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockPickRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::BookEditPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BookEditPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::BossEventPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BossEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CameraAimAssistActorPriorityPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistActorPriorityPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CameraAimAssistInstructionPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistInstructionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CameraAimAssistPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CameraAimAssistPresetsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPresetsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CameraInstructionPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraInstructionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CameraPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CameraPresetsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPresetsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CameraShakePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraShakePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CameraSplinePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraSplinePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ChangeDimensionPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeDimensionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ChangeMobPropertyPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeMobPropertyPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ChunkRadiusUpdatedPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChunkRadiusUpdatedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundAttributeLayerSyncPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundAttributeLayerSyncPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundCloseFormPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundCloseFormPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundControlSchemeSetPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundControlSchemeSetPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundDataDrivenUICloseScreenPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ClientBoundDataDrivenUICloseScreenPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundDataDrivenUIReloadPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDataDrivenUIReloadPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundDataDrivenUIShowScreenPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ClientBoundDataDrivenUIShowScreenPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundDataStorePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDataStorePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundDebugRendererPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDebugRendererPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundMapItemDataPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundMapItemDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundMatchmakingStatePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundMatchmakingStatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundMatchmakingStatePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundMatchmakingStatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundPlayAudioContentPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundPlayAudioContentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundPlayAudioContentPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundPlayAudioContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundStonecutterSetRecipePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundStonecutterSetRecipePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ClientBoundStonecutterSetRecipePacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundStonecutterSetRecipePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundTextureShiftPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundTextureShiftPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientBoundUpdateSoundDataPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundUpdateSoundDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientCacheBlobStatusPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheBlobStatusPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientCacheMissResponsePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheMissResponsePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientCacheStatusPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheStatusPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ClientToServerHandshakePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientToServerHandshakePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CodeBuilderPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CodeBuilderSourcePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderSourcePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CommandBlockUpdatePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandBlockUpdatePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CommandOutputPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandOutputPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CommandRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CompletedUsingItemPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CompletedUsingItemPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ContainerClosePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerClosePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ContainerOpenPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerOpenPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ContainerRegistryCleanupPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerRegistryCleanupPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ContainerSetDataPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerSetDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CorrectPlayerMovePredictionPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CorrectPlayerMovePredictionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CraftingDataPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CraftingDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CreatePhotoPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreatePhotoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CreativeContentPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreativeContentPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::CurrentStructureFeaturePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CurrentStructureFeaturePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::DeathInfoPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DeathInfoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::DebugDrawerPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugDrawerPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::DebugInfoPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugInfoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::DimensionDataPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DimensionDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::DisconnectPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DisconnectPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::EditorNetworkPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EditorNetworkPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::EduUriResourcePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EduUriResourcePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::EducationSettingsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EducationSettingsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::EmoteListPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmoteListPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::EmotePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmotePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::FeatureRegistryPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(FeatureRegistryPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::GameRulesChangedPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameRulesChangedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::GameTestRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::GameTestResultsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestResultsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::GraphicsParameterOverridePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GraphicsParameterOverridePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::GuiDataPickItemPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GuiDataPickItemPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::HurtArmorPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(HurtArmorPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::InteractPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InteractPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::InventoryContentPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryContentPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::InventorySlotPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventorySlotPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::InventoryTransactionPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryTransactionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ItemComponentPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemComponentPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ItemStackRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ItemStackResponsePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackResponsePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::JigsawStructureDataPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(JigsawStructureDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::LabTablePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LabTablePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::LecternUpdatePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LecternUpdatePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::LegacyTelemetryEventPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LegacyTelemetryEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::LessonProgressPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LessonProgressPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::LevelChunkPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelChunkPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::LevelEventGenericPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventGenericPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::LevelEventPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::LevelSoundEventPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::LocatorBarPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LocatorBarPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::LoginPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LoginPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::MapCreateLockedCopyPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapCreateLockedCopyPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::MapInfoRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapInfoRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::MobArmorEquipmentPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobArmorEquipmentPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::MobEffectPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEffectPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::MobEquipmentPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEquipmentPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ModalFormRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ModalFormResponsePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormResponsePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::MotionPredictionHintsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MotionPredictionHintsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::MoveActorAbsolutePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorAbsolutePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::MoveActorDeltaPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorDeltaPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::MovePlayerPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovePlayerPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::MovementEffectPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementEffectPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::MovementPredictionSyncPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementPredictionSyncPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::MultiplayerSettingsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MultiplayerSettingsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::NetworkChunkPublisherUpdatePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkChunkPublisherUpdatePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::NetworkSettingsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkSettingsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::NetworkStackLatencyPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkStackLatencyPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::NpcDialoguePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcDialoguePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::NpcRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::OnScreenTextureAnimationPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OnScreenTextureAnimationPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::OpenSignPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OpenSignPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PacketViolationWarningPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PacketViolationWarningPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PartyChangedPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PartyChangedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PartyDestinationCookieResponsePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PartyDestinationCookieResponsePacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PhotoTransferPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PhotoTransferPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlaySoundPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlaySoundPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayStatusPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayStatusPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerActionPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerActionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerArmorDamagePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerArmorDamagePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerAuthInputPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerAuthInputPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerEnchantOptionsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerEnchantOptionsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerFogPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerFogPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerHotbarPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerHotbarPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerListPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerListPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerLocationPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerLocationPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerSkinPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerSkinPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerStartItemCooldownPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerStartItemCooldownPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerToggleCrafterSlotRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PlayerToggleCrafterSlotRequestPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerUpdateEntityOverridesPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerUpdateEntityOverridesPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PlayerVideoCapturePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerVideoCapturePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PositionTrackingDBClientRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBClientRequestPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PositionTrackingDBServerBroadcastPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBServerBroadcastPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::PurchaseReceiptPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PurchaseReceiptPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::RecordStartedPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::RecordStartedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RecordStartedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RecordStartedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::RefreshEntitlementsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RefreshEntitlementsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::RemoveActorPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveActorPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::RemoveObjectivePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveObjectivePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::RemoveVolumeEntityPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveVolumeEntityPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::RequestAbilityPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestAbilityPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::RequestChunkRadiusPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestChunkRadiusPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::RequestNetworkSettingsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestNetworkSettingsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::RequestPermissionsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestPermissionsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ResourcePackChunkDataPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ResourcePackChunkRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ResourcePackClientResponsePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackClientResponsePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ResourcePackDataInfoPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackDataInfoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ResourcePackStackPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackStackPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ResourcePacksInfoPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePacksInfoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ResourcePacksReadyForValidationPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ResourcePacksReadyForValidationPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::RespawnPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RespawnPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ScriptMessagePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ScriptMessagePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SendPartyDestinationCookiePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SendPartyDestinationCookiePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerBoundCursorItemDragPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundCursorItemDragPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundCursorItemDragPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundCursorItemDragPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerBoundDataDrivenClosedPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDataDrivenClosedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerBoundDataStorePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDataStorePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerBoundDiagnosticsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDiagnosticsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerBoundLoadingScreenPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundLoadingScreenPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerBoundMatchmakingCancelPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundMatchmakingCancelPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundMatchmakingCancelPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundMatchmakingCancelPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerBoundPackSettingChangePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundPackSettingChangePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerBoundRegisterAudioContentPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundRegisterAudioContentPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ServerBoundRegisterAudioContentPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundRegisterAudioContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerBoundStonecutterSetRecipePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundStonecutterSetRecipePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ServerBoundStonecutterSetRecipePacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundStonecutterSetRecipePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerPlayerPostMovePositionPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPlayerPostMovePositionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerPresenceInfoPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPresenceInfoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerSettingsRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerSettingsResponsePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsResponsePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerStatsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStatsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerStoreInfoPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStoreInfoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ServerToClientHandshakePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerToClientHandshakePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetActorDataPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetActorLinkPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorLinkPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetActorMotionPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorMotionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetCommandsEnabledPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetCommandsEnabledPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetDefaultGameTypePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDefaultGameTypePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetDifficultyPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDifficultyPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetDisplayObjectivePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDisplayObjectivePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetHealthPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHealthPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetHudPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHudPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetLastHurtByPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLastHurtByPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetLocalPlayerAsInitializedPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLocalPlayerAsInitializedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetPassengerOfBlockPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetPassengerOfBlockPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPassengerOfBlockPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetPassengerOfBlockPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetPlayerFurnaceOptionsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetPlayerFurnaceOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerFurnaceOptionsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetPlayerFurnaceOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetPlayerGameTypePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerGameTypePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetPlayerInventoryOptionsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerInventoryOptionsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetScorePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScorePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetScoreboardIdentityPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScoreboardIdentityPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetSpawnPositionPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetSpawnPositionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetTimePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTimePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SetTitlePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTitlePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SettingsCommandPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SettingsCommandPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ShowCreditsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowCreditsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ShowProfilePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowProfilePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ShowStoreOfferPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowStoreOfferPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SimpleEventPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimpleEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SimulationTypePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimulationTypePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SpawnExperienceOrbPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnExperienceOrbPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SpawnParticleEffectPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnParticleEffectPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::StartGamePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StartGamePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::StopSoundPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StopSoundPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::StructureBlockUpdatePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureBlockUpdatePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::StructureDataRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::StructureDataResponsePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataResponsePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SubChunkPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SubChunkRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SubClientLoginPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubClientLoginPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SyncActorPropertyPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncActorPropertyPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::SyncWorldClocksPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncWorldClocksPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::TakeItemActorPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TakeItemActorPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::TextPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TextPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::TickingAreaLoadStatusPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TickingAreaLoadStatusPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::ToastRequestPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ToastRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::TransferPlayerPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TransferPlayerPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::TrimDataPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TrimDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UnlockedRecipesPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UnlockedRecipesPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UpdateAbilitiesPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAbilitiesPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UpdateAdventureSettingsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAdventureSettingsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UpdateAttributesPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAttributesPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UpdateBlockPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UpdateBlockSyncedPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockSyncedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UpdateClientInputLocksPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientInputLocksPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UpdateClientOptionsPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientOptionsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UpdateEquipPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateEquipPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UpdatePlayerGameTypePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdatePlayerGameTypePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UpdateSoftEnumPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSoftEnumPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UpdateSubChunkBlocksPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSubChunkBlocksPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::UpdateTradePacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateTradePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::VoxelShapesPacket(pk) => {
                match <<V2225 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::ProtoCodec>::serialize(
                    pk.as_ref(),
                    stream,
                ) {
                    Ok(()) => {}
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(VoxelShapesPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            V2225::Unknown(pk) => {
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
            <<V2225 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ActorEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ActorPickRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ActorPickRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AddActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddActorPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AddBehaviourTreePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddBehaviourTreePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AddItemActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddItemActorPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AddPaintingPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPaintingPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AddPlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddPlayerPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AddVolumeEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AddVolumeEntityPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AgentActionEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentActionEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AgentAnimationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AgentAnimationPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AnimateEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimateEntityPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AnimatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnimatePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AnvilDamagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AnvilDamagePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AutomationClientConnectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AutomationClientConnectPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AvailableActorIdentifiersPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableActorIdentifiersPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AvailableCommandsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AvailableCommandsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::AwardAchievementPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(AwardAchievementPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::BiomeDefinitionListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BiomeDefinitionListPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::BlockActorDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockActorDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::BlockEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::BlockPickRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BlockPickRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::BookEditPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BookEditPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::BossEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(BossEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CameraAimAssistActorPriorityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistActorPriorityPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CameraAimAssistInstructionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistInstructionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CameraAimAssistPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CameraAimAssistPresetsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraAimAssistPresetsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CameraInstructionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraInstructionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CameraPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CameraPresetsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraPresetsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CameraShakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraShakePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CameraSplinePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CameraSplinePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ChangeDimensionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeDimensionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ChangeMobPropertyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChangeMobPropertyPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ChunkRadiusUpdatedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ChunkRadiusUpdatedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientBoundAttributeLayerSyncPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundAttributeLayerSyncPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientBoundCloseFormPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundCloseFormPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientBoundControlSchemeSetPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundControlSchemeSetPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => {
                        V2225::ClientBoundDataDrivenUICloseScreenPacket(Box::new(pk))
                    }
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ClientBoundDataDrivenUICloseScreenPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientBoundDataDrivenUIReloadPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDataDrivenUIReloadPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => {
                        V2225::ClientBoundDataDrivenUIShowScreenPacket(Box::new(pk))
                    }
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ClientBoundDataDrivenUIShowScreenPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientBoundDataStorePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDataStorePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientBoundDebugRendererPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundDebugRendererPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientBoundMapItemDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundMapItemDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundMatchmakingStatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundMatchmakingStatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientBoundMatchmakingStatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundMatchmakingStatePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundMatchmakingStatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundPlayAudioContentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundPlayAudioContentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientBoundPlayAudioContentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundPlayAudioContentPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundPlayAudioContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundStonecutterSetRecipePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundStonecutterSetRecipePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientBoundStonecutterSetRecipePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ClientBoundStonecutterSetRecipePacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundStonecutterSetRecipePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientBoundTextureShiftPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundTextureShiftPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientBoundUpdateSoundDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientBoundUpdateSoundDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientCacheBlobStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheBlobStatusPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientCacheMissResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheMissResponsePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientCacheStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientCacheStatusPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ClientToServerHandshakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ClientToServerHandshakePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CodeBuilderPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CodeBuilderSourcePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CodeBuilderSourcePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CommandBlockUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandBlockUpdatePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CommandOutputPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandOutputPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CommandRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CommandRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CompletedUsingItemPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CompletedUsingItemPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ContainerClosePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerClosePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ContainerOpenPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerOpenPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ContainerRegistryCleanupPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerRegistryCleanupPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ContainerSetDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ContainerSetDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CorrectPlayerMovePredictionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CorrectPlayerMovePredictionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CraftingDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CraftingDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CreatePhotoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreatePhotoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CreativeContentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CreativeContentPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::CurrentStructureFeaturePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(CurrentStructureFeaturePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::DeathInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DeathInfoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::DebugDrawerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugDrawerPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::DebugInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DebugInfoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::DimensionDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DimensionDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::DisconnectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(DisconnectPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::EditorNetworkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EditorNetworkPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::EduUriResourcePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EduUriResourcePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::EducationSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EducationSettingsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::EmoteListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmoteListPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::EmotePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(EmotePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::FeatureRegistryPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(FeatureRegistryPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::GameRulesChangedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameRulesChangedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::GameTestRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::GameTestResultsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GameTestResultsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::GraphicsParameterOverridePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GraphicsParameterOverridePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::GuiDataPickItemPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(GuiDataPickItemPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::HurtArmorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(HurtArmorPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::InteractPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InteractPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::InventoryContentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryContentPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::InventorySlotPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventorySlotPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::InventoryTransactionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(InventoryTransactionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ItemComponentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemComponentPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ItemStackRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ItemStackResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ItemStackResponsePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::JigsawStructureDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(JigsawStructureDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::LabTablePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LabTablePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::LecternUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LecternUpdatePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::LegacyTelemetryEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LegacyTelemetryEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::LessonProgressPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LessonProgressPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::LevelChunkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelChunkPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::LevelEventGenericPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventGenericPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::LevelEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::LevelSoundEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LevelSoundEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::LocatorBarPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LocatorBarPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::LoginPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(LoginPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::MapCreateLockedCopyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapCreateLockedCopyPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::MapInfoRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MapInfoRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::MobArmorEquipmentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobArmorEquipmentPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::MobEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEffectPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::MobEquipmentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MobEquipmentPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ModalFormRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ModalFormResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ModalFormResponsePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::MotionPredictionHintsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MotionPredictionHintsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::MoveActorAbsolutePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorAbsolutePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::MoveActorDeltaPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MoveActorDeltaPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::MovePlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovePlayerPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::MovementEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementEffectPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::MovementPredictionSyncPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MovementPredictionSyncPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::MultiplayerSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(MultiplayerSettingsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::NetworkChunkPublisherUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkChunkPublisherUpdatePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::NetworkSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkSettingsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::NetworkStackLatencyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NetworkStackLatencyPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::NpcDialoguePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcDialoguePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::NpcRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(NpcRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::OnScreenTextureAnimationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OnScreenTextureAnimationPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::OpenSignPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(OpenSignPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PacketViolationWarningPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PacketViolationWarningPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PartyChangedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PartyChangedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PartyDestinationCookieResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PartyDestinationCookieResponsePacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PhotoTransferPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PhotoTransferPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlaySoundPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlaySoundPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayStatusPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerActionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerActionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerArmorDamagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerArmorDamagePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerAuthInputPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerAuthInputPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerEnchantOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerEnchantOptionsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerFogPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerFogPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerHotbarPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerHotbarPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerListPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerListPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerLocationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerLocationPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerSkinPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerSkinPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerStartItemCooldownPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerStartItemCooldownPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerToggleCrafterSlotRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PlayerToggleCrafterSlotRequestPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerUpdateEntityOverridesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerUpdateEntityOverridesPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PlayerVideoCapturePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PlayerVideoCapturePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PositionTrackingDBClientRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBClientRequestPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => {
                        V2225::PositionTrackingDBServerBroadcastPacket(Box::new(pk))
                    }
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                PositionTrackingDBServerBroadcastPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::PurchaseReceiptPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(PurchaseReceiptPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::RecordStartedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::RecordStartedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::RecordStartedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RecordStartedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RecordStartedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::RefreshEntitlementsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RefreshEntitlementsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::RemoveActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveActorPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::RemoveObjectivePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveObjectivePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::RemoveVolumeEntityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RemoveVolumeEntityPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::RequestAbilityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestAbilityPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::RequestChunkRadiusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestChunkRadiusPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::RequestNetworkSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestNetworkSettingsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::RequestPermissionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RequestPermissionsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ResourcePackChunkDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ResourcePackChunkRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackChunkRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ResourcePackClientResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackClientResponsePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ResourcePackDataInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackDataInfoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ResourcePackStackPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePackStackPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ResourcePacksInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ResourcePacksInfoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ResourcePacksReadyForValidationPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ResourcePacksReadyForValidationPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::RespawnPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(RespawnPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ScriptMessagePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ScriptMessagePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SendPartyDestinationCookiePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SendPartyDestinationCookiePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerBoundCursorItemDragPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundCursorItemDragPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerBoundCursorItemDragPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundCursorItemDragPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundCursorItemDragPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerBoundDataDrivenClosedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDataDrivenClosedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerBoundDataStorePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDataStorePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerBoundDiagnosticsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundDiagnosticsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerBoundLoadingScreenPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundLoadingScreenPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerBoundMatchmakingCancelPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundMatchmakingCancelPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerBoundMatchmakingCancelPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundMatchmakingCancelPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundMatchmakingCancelPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerBoundPackSettingChangePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerBoundPackSettingChangePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerBoundRegisterAudioContentPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundRegisterAudioContentPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerBoundRegisterAudioContentPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ServerBoundRegisterAudioContentPacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundRegisterAudioContentPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerBoundStonecutterSetRecipePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerBoundStonecutterSetRecipePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerBoundStonecutterSetRecipePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(
                                ServerBoundStonecutterSetRecipePacket
                            ),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerBoundStonecutterSetRecipePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerPlayerPostMovePositionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPlayerPostMovePositionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerPresenceInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerPresenceInfoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerSettingsRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerSettingsResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerSettingsResponsePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerStatsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStatsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerStoreInfoPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerStoreInfoPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ServerToClientHandshakePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ServerToClientHandshakePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetActorDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetActorLinkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorLinkPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetActorMotionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetActorMotionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetCommandsEnabledPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetCommandsEnabledPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetDefaultGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDefaultGameTypePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetDifficultyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDifficultyPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetDisplayObjectivePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetDisplayObjectivePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetHealthPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHealthPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetHudPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetHudPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetLastHurtByPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLastHurtByPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetLocalPlayerAsInitializedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetLocalPlayerAsInitializedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetPassengerOfBlockPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetPassengerOfBlockPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetPassengerOfBlockPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPassengerOfBlockPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetPassengerOfBlockPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetPlayerFurnaceOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetPlayerFurnaceOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetPlayerFurnaceOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerFurnaceOptionsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetPlayerFurnaceOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetPlayerGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerGameTypePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetPlayerInventoryOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetPlayerInventoryOptionsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetScorePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScorePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetScoreboardIdentityPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetScoreboardIdentityPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetSpawnPositionPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetSpawnPositionPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetTimePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTimePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SetTitlePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SetTitlePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SettingsCommandPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SettingsCommandPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ShowCreditsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowCreditsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ShowProfilePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowProfilePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ShowStoreOfferPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ShowStoreOfferPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SimpleEventPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimpleEventPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SimulationTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SimulationTypePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SpawnExperienceOrbPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnExperienceOrbPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SpawnParticleEffectPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SpawnParticleEffectPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::StartGamePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StartGamePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::StopSoundPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StopSoundPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::StructureBlockUpdatePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureBlockUpdatePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::StructureDataRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::StructureDataResponsePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(StructureDataResponsePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SubChunkPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SubChunkRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubChunkRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SubClientLoginPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SubClientLoginPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SyncActorPropertyPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncActorPropertyPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::SyncWorldClocksPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(SyncWorldClocksPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::TakeItemActorPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TakeItemActorPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::TextPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TextPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::TickingAreaLoadStatusPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TickingAreaLoadStatusPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::ToastRequestPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(ToastRequestPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::TransferPlayerPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TransferPlayerPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::TrimDataPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(TrimDataPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UnlockedRecipesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UnlockedRecipesPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UpdateAbilitiesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAbilitiesPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UpdateAdventureSettingsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAdventureSettingsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UpdateAttributesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateAttributesPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UpdateBlockPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UpdateBlockSyncedPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateBlockSyncedPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UpdateClientInputLocksPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientInputLocksPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UpdateClientOptionsPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateClientOptionsPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UpdateEquipPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateEquipPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UpdatePlayerGameTypePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdatePlayerGameTypePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UpdateSoftEnumPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSoftEnumPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UpdateSubChunkBlocksPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateSubChunkBlocksPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::UpdateTradePacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(UpdateTradePacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID,
                            error: err,
                        });
                    }
                }
            }
            <<V2225 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::Packet>::ID => {
                match <<V2225 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::ProtoCodec>::deserialize(
                    stream,
                ) {
                    Ok(pk) => V2225::VoxelShapesPacket(Box::new(pk)),
                    Err(err) => {
                        return Err(nexus_protocol_codec::error::PacketCodecError::InvalidPacket {
                            packet_name: stringify!(VoxelShapesPacket),
                            packet_id: <<V2225 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::Packet>::ID,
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
                V2225::Unknown(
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
                V2225::ActorEventPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ActorPickRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AddActorPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AddBehaviourTreePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AddItemActorPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AddPaintingPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AddPlayerPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AddVolumeEntityPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AgentActionEventPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AgentAnimationPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AnimateEntityPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AnimatePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AnvilDamagePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AutomationClientConnectPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AvailableActorIdentifiersPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AvailableCommandsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::AwardAchievementPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::BiomeDefinitionListPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::BlockActorDataPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::BlockEventPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::BlockPickRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::BookEditPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::BossEventPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CameraAimAssistActorPriorityPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CameraAimAssistInstructionPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CameraAimAssistPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CameraAimAssistPresetsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CameraInstructionPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CameraPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CameraPresetsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CameraShakePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CameraSplinePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ChangeDimensionPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ChangeMobPropertyPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ChunkRadiusUpdatedPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundAttributeLayerSyncPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundCloseFormPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundControlSchemeSetPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundDataDrivenUICloseScreenPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundDataDrivenUIReloadPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundDataDrivenUIShowScreenPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundDataStorePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundDebugRendererPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundMapItemDataPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundMatchmakingStatePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundMatchmakingStatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundPlayAudioContentPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundPlayAudioContentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundStonecutterSetRecipePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundStonecutterSetRecipePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundTextureShiftPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientBoundUpdateSoundDataPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientCacheBlobStatusPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientCacheMissResponsePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientCacheStatusPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ClientToServerHandshakePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CodeBuilderPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CodeBuilderSourcePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CommandBlockUpdatePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CommandOutputPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CommandRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CompletedUsingItemPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ContainerClosePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ContainerOpenPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ContainerRegistryCleanupPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ContainerSetDataPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CorrectPlayerMovePredictionPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CraftingDataPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CreatePhotoPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CreativeContentPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::CurrentStructureFeaturePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::DeathInfoPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::DebugDrawerPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::DebugInfoPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::DimensionDataPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::DisconnectPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::EditorNetworkPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::EduUriResourcePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::EducationSettingsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::EmoteListPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::EmotePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::FeatureRegistryPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::GameRulesChangedPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::GameTestRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::GameTestResultsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::GraphicsParameterOverridePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::GuiDataPickItemPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::HurtArmorPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::InteractPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::InventoryContentPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::InventorySlotPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::InventoryTransactionPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ItemComponentPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ItemStackRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ItemStackResponsePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::JigsawStructureDataPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::LabTablePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::LecternUpdatePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::LegacyTelemetryEventPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::LessonProgressPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::LevelChunkPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::LevelEventGenericPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::LevelEventPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::LevelSoundEventPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::LocatorBarPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::LoginPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::MapCreateLockedCopyPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::MapInfoRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::MobArmorEquipmentPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::MobEffectPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::MobEquipmentPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ModalFormRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ModalFormResponsePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::MotionPredictionHintsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::MoveActorAbsolutePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::MoveActorDeltaPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::MovePlayerPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::MovementEffectPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::MovementPredictionSyncPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::MultiplayerSettingsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::NetworkChunkPublisherUpdatePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::NetworkSettingsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::NetworkStackLatencyPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::NpcDialoguePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::NpcRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::OnScreenTextureAnimationPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::OpenSignPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PacketViolationWarningPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PartyChangedPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PartyDestinationCookieResponsePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PhotoTransferPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlaySoundPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayStatusPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerActionPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerArmorDamagePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerAuthInputPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerEnchantOptionsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerFogPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerHotbarPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerListPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerLocationPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerSkinPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerStartItemCooldownPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerToggleCrafterSlotRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerUpdateEntityOverridesPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PlayerVideoCapturePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PositionTrackingDBClientRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PositionTrackingDBServerBroadcastPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::PurchaseReceiptPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::RecordStartedPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::RecordStartedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::RefreshEntitlementsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::RemoveActorPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::RemoveObjectivePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::RemoveVolumeEntityPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::RequestAbilityPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::RequestChunkRadiusPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::RequestNetworkSettingsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::RequestPermissionsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ResourcePackChunkDataPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ResourcePackChunkRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ResourcePackClientResponsePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ResourcePackDataInfoPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ResourcePackStackPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ResourcePacksInfoPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ResourcePacksReadyForValidationPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::RespawnPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ScriptMessagePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SendPartyDestinationCookiePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerBoundCursorItemDragPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerBoundCursorItemDragPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerBoundDataDrivenClosedPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerBoundDataStorePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerBoundDiagnosticsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerBoundLoadingScreenPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerBoundMatchmakingCancelPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerBoundMatchmakingCancelPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerBoundPackSettingChangePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerBoundRegisterAudioContentPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerBoundRegisterAudioContentPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerBoundStonecutterSetRecipePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerBoundStonecutterSetRecipePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerPlayerPostMovePositionPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerPresenceInfoPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerSettingsRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerSettingsResponsePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerStatsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerStoreInfoPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ServerToClientHandshakePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetActorDataPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetActorLinkPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetActorMotionPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetCommandsEnabledPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetDefaultGameTypePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetDifficultyPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetDisplayObjectivePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetHealthPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetHudPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetLastHurtByPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetLocalPlayerAsInitializedPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetPassengerOfBlockPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetPassengerOfBlockPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetPlayerFurnaceOptionsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetPlayerFurnaceOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetPlayerGameTypePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetPlayerInventoryOptionsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetScorePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetScoreboardIdentityPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetSpawnPositionPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetTimePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SetTitlePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SettingsCommandPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ShowCreditsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ShowProfilePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ShowStoreOfferPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SimpleEventPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SimulationTypePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SpawnExperienceOrbPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SpawnParticleEffectPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::StartGamePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::StopSoundPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::StructureBlockUpdatePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::StructureDataRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::StructureDataResponsePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SubChunkPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SubChunkRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SubClientLoginPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SyncActorPropertyPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::SyncWorldClocksPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::TakeItemActorPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::TextPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::TickingAreaLoadStatusPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::ToastRequestPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::TransferPlayerPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::TrimDataPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UnlockedRecipesPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UpdateAbilitiesPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UpdateAdventureSettingsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UpdateAttributesPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UpdateBlockPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UpdateBlockSyncedPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UpdateClientInputLocksPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UpdateClientOptionsPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UpdateEquipPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UpdatePlayerGameTypePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UpdateSoftEnumPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UpdateSubChunkBlocksPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::UpdateTradePacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::VoxelShapesPacket(pk) => {
                    <<V2225 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::ProtoCodec>::size_hint(
                        pk.as_ref(),
                    )
                }
                V2225::Unknown(pk) => pk.buf.len(),
            }
    }
    #[inline]
    fn id(&self) -> u16 {
        match self {
            V2225::ActorEventPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ActorEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ActorPickRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ActorPickRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AddActorPacket(_) => {
                <<V2225 as ProtoVersionPackets>::AddActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AddBehaviourTreePacket(_) => {
                <<V2225 as ProtoVersionPackets>::AddBehaviourTreePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AddItemActorPacket(_) => {
                <<V2225 as ProtoVersionPackets>::AddItemActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AddPaintingPacket(_) => {
                <<V2225 as ProtoVersionPackets>::AddPaintingPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AddPlayerPacket(_) => {
                <<V2225 as ProtoVersionPackets>::AddPlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AddVolumeEntityPacket(_) => {
                <<V2225 as ProtoVersionPackets>::AddVolumeEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AgentActionEventPacket(_) => {
                <<V2225 as ProtoVersionPackets>::AgentActionEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AgentAnimationPacket(_) => {
                <<V2225 as ProtoVersionPackets>::AgentAnimationPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AnimateEntityPacket(_) => {
                <<V2225 as ProtoVersionPackets>::AnimateEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AnimatePacket(_) => {
                <<V2225 as ProtoVersionPackets>::AnimatePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AnvilDamagePacket(_) => {
                <<V2225 as ProtoVersionPackets>::AnvilDamagePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AutomationClientConnectPacket(_) => {
                <<V2225 as ProtoVersionPackets>::AutomationClientConnectPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AvailableActorIdentifiersPacket(_) => {
                <<V2225 as ProtoVersionPackets>::AvailableActorIdentifiersPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AvailableCommandsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::AvailableCommandsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::AwardAchievementPacket(_) => {
                <<V2225 as ProtoVersionPackets>::AwardAchievementPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::BiomeDefinitionListPacket(_) => {
                <<V2225 as ProtoVersionPackets>::BiomeDefinitionListPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::BlockActorDataPacket(_) => {
                <<V2225 as ProtoVersionPackets>::BlockActorDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::BlockEventPacket(_) => {
                <<V2225 as ProtoVersionPackets>::BlockEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::BlockPickRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::BlockPickRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::BookEditPacket(_) => {
                <<V2225 as ProtoVersionPackets>::BookEditPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::BossEventPacket(_) => {
                <<V2225 as ProtoVersionPackets>::BossEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CameraAimAssistActorPriorityPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CameraAimAssistActorPriorityPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CameraAimAssistInstructionPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CameraAimAssistInstructionPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CameraAimAssistPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CameraAimAssistPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CameraAimAssistPresetsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CameraAimAssistPresetsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CameraInstructionPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CameraInstructionPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CameraPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CameraPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CameraPresetsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CameraPresetsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CameraShakePacket(_) => {
                <<V2225 as ProtoVersionPackets>::CameraShakePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CameraSplinePacket(_) => {
                <<V2225 as ProtoVersionPackets>::CameraSplinePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ChangeDimensionPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ChangeDimensionPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ChangeMobPropertyPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ChangeMobPropertyPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ChunkRadiusUpdatedPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ChunkRadiusUpdatedPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundAttributeLayerSyncPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundAttributeLayerSyncPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundCloseFormPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundCloseFormPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundControlSchemeSetPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundControlSchemeSetPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundDataDrivenUICloseScreenPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUICloseScreenPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundDataDrivenUIReloadPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIReloadPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundDataDrivenUIShowScreenPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundDataDrivenUIShowScreenPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundDataStorePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundDataStorePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundDebugRendererPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundDebugRendererPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundMapItemDataPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundMapItemDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundMatchmakingStatePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundMatchmakingStatePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundPlayAudioContentPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundPlayAudioContentPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundStonecutterSetRecipePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundStonecutterSetRecipePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundTextureShiftPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundTextureShiftPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientBoundUpdateSoundDataPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientBoundUpdateSoundDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientCacheBlobStatusPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientCacheBlobStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientCacheMissResponsePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientCacheMissResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientCacheStatusPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientCacheStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ClientToServerHandshakePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ClientToServerHandshakePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CodeBuilderPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CodeBuilderPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CodeBuilderSourcePacket(_) => {
                <<V2225 as ProtoVersionPackets>::CodeBuilderSourcePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CommandBlockUpdatePacket(_) => {
                <<V2225 as ProtoVersionPackets>::CommandBlockUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CommandOutputPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CommandOutputPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CommandRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CommandRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CompletedUsingItemPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CompletedUsingItemPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ContainerClosePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ContainerClosePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ContainerOpenPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ContainerOpenPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ContainerRegistryCleanupPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ContainerRegistryCleanupPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ContainerSetDataPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ContainerSetDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CorrectPlayerMovePredictionPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CorrectPlayerMovePredictionPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CraftingDataPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CraftingDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CreatePhotoPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CreatePhotoPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CreativeContentPacket(_) => {
                <<V2225 as ProtoVersionPackets>::CreativeContentPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::CurrentStructureFeaturePacket(_) => {
                <<V2225 as ProtoVersionPackets>::CurrentStructureFeaturePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::DeathInfoPacket(_) => {
                <<V2225 as ProtoVersionPackets>::DeathInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::DebugDrawerPacket(_) => {
                <<V2225 as ProtoVersionPackets>::DebugDrawerPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::DebugInfoPacket(_) => {
                <<V2225 as ProtoVersionPackets>::DebugInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::DimensionDataPacket(_) => {
                <<V2225 as ProtoVersionPackets>::DimensionDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::DisconnectPacket(_) => {
                <<V2225 as ProtoVersionPackets>::DisconnectPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::EditorNetworkPacket(_) => {
                <<V2225 as ProtoVersionPackets>::EditorNetworkPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::EduUriResourcePacket(_) => {
                <<V2225 as ProtoVersionPackets>::EduUriResourcePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::EducationSettingsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::EducationSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::EmoteListPacket(_) => {
                <<V2225 as ProtoVersionPackets>::EmoteListPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::EmotePacket(_) => {
                <<V2225 as ProtoVersionPackets>::EmotePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::FeatureRegistryPacket(_) => {
                <<V2225 as ProtoVersionPackets>::FeatureRegistryPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::GameRulesChangedPacket(_) => {
                <<V2225 as ProtoVersionPackets>::GameRulesChangedPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::GameTestRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::GameTestRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::GameTestResultsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::GameTestResultsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::GraphicsParameterOverridePacket(_) => {
                <<V2225 as ProtoVersionPackets>::GraphicsParameterOverridePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::GuiDataPickItemPacket(_) => {
                <<V2225 as ProtoVersionPackets>::GuiDataPickItemPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::HurtArmorPacket(_) => {
                <<V2225 as ProtoVersionPackets>::HurtArmorPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::InteractPacket(_) => {
                <<V2225 as ProtoVersionPackets>::InteractPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::InventoryContentPacket(_) => {
                <<V2225 as ProtoVersionPackets>::InventoryContentPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::InventorySlotPacket(_) => {
                <<V2225 as ProtoVersionPackets>::InventorySlotPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::InventoryTransactionPacket(_) => {
                <<V2225 as ProtoVersionPackets>::InventoryTransactionPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ItemComponentPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ItemComponentPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ItemStackRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ItemStackRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ItemStackResponsePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ItemStackResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::JigsawStructureDataPacket(_) => {
                <<V2225 as ProtoVersionPackets>::JigsawStructureDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::LabTablePacket(_) => {
                <<V2225 as ProtoVersionPackets>::LabTablePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::LecternUpdatePacket(_) => {
                <<V2225 as ProtoVersionPackets>::LecternUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::LegacyTelemetryEventPacket(_) => {
                <<V2225 as ProtoVersionPackets>::LegacyTelemetryEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::LessonProgressPacket(_) => {
                <<V2225 as ProtoVersionPackets>::LessonProgressPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::LevelChunkPacket(_) => {
                <<V2225 as ProtoVersionPackets>::LevelChunkPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::LevelEventGenericPacket(_) => {
                <<V2225 as ProtoVersionPackets>::LevelEventGenericPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::LevelEventPacket(_) => {
                <<V2225 as ProtoVersionPackets>::LevelEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::LevelSoundEventPacket(_) => {
                <<V2225 as ProtoVersionPackets>::LevelSoundEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::LocatorBarPacket(_) => {
                <<V2225 as ProtoVersionPackets>::LocatorBarPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::LoginPacket(_) => {
                <<V2225 as ProtoVersionPackets>::LoginPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::MapCreateLockedCopyPacket(_) => {
                <<V2225 as ProtoVersionPackets>::MapCreateLockedCopyPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::MapInfoRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::MapInfoRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::MobArmorEquipmentPacket(_) => {
                <<V2225 as ProtoVersionPackets>::MobArmorEquipmentPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::MobEffectPacket(_) => {
                <<V2225 as ProtoVersionPackets>::MobEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::MobEquipmentPacket(_) => {
                <<V2225 as ProtoVersionPackets>::MobEquipmentPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ModalFormRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ModalFormRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ModalFormResponsePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ModalFormResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::MotionPredictionHintsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::MotionPredictionHintsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::MoveActorAbsolutePacket(_) => {
                <<V2225 as ProtoVersionPackets>::MoveActorAbsolutePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::MoveActorDeltaPacket(_) => {
                <<V2225 as ProtoVersionPackets>::MoveActorDeltaPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::MovePlayerPacket(_) => {
                <<V2225 as ProtoVersionPackets>::MovePlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::MovementEffectPacket(_) => {
                <<V2225 as ProtoVersionPackets>::MovementEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::MovementPredictionSyncPacket(_) => {
                <<V2225 as ProtoVersionPackets>::MovementPredictionSyncPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::MultiplayerSettingsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::MultiplayerSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::NetworkChunkPublisherUpdatePacket(_) => {
                <<V2225 as ProtoVersionPackets>::NetworkChunkPublisherUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::NetworkSettingsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::NetworkSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::NetworkStackLatencyPacket(_) => {
                <<V2225 as ProtoVersionPackets>::NetworkStackLatencyPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::NpcDialoguePacket(_) => {
                <<V2225 as ProtoVersionPackets>::NpcDialoguePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::NpcRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::NpcRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::OnScreenTextureAnimationPacket(_) => {
                <<V2225 as ProtoVersionPackets>::OnScreenTextureAnimationPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::OpenSignPacket(_) => {
                <<V2225 as ProtoVersionPackets>::OpenSignPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PacketViolationWarningPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PacketViolationWarningPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PartyChangedPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PartyChangedPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PartyDestinationCookieResponsePacket(_) => {
                <<V2225 as ProtoVersionPackets>::PartyDestinationCookieResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PhotoTransferPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PhotoTransferPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlaySoundPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlaySoundPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayStatusPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerActionPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerActionPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerArmorDamagePacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerArmorDamagePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerAuthInputPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerAuthInputPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerEnchantOptionsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerEnchantOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerFogPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerFogPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerHotbarPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerHotbarPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerListPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerListPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerLocationPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerLocationPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerSkinPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerSkinPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerStartItemCooldownPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerStartItemCooldownPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerToggleCrafterSlotRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerToggleCrafterSlotRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerUpdateEntityOverridesPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerUpdateEntityOverridesPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PlayerVideoCapturePacket(_) => {
                <<V2225 as ProtoVersionPackets>::PlayerVideoCapturePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PositionTrackingDBClientRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PositionTrackingDBClientRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PositionTrackingDBServerBroadcastPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PositionTrackingDBServerBroadcastPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::PurchaseReceiptPacket(_) => {
                <<V2225 as ProtoVersionPackets>::PurchaseReceiptPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::RecordStartedPacket(_) => {
                <<V2225 as ProtoVersionPackets>::RecordStartedPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::RefreshEntitlementsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::RefreshEntitlementsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::RemoveActorPacket(_) => {
                <<V2225 as ProtoVersionPackets>::RemoveActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::RemoveObjectivePacket(_) => {
                <<V2225 as ProtoVersionPackets>::RemoveObjectivePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::RemoveVolumeEntityPacket(_) => {
                <<V2225 as ProtoVersionPackets>::RemoveVolumeEntityPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::RequestAbilityPacket(_) => {
                <<V2225 as ProtoVersionPackets>::RequestAbilityPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::RequestChunkRadiusPacket(_) => {
                <<V2225 as ProtoVersionPackets>::RequestChunkRadiusPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::RequestNetworkSettingsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::RequestNetworkSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::RequestPermissionsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::RequestPermissionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ResourcePackChunkDataPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ResourcePackChunkDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ResourcePackChunkRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ResourcePackChunkRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ResourcePackClientResponsePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ResourcePackClientResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ResourcePackDataInfoPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ResourcePackDataInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ResourcePackStackPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ResourcePackStackPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ResourcePacksInfoPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ResourcePacksInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ResourcePacksReadyForValidationPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ResourcePacksReadyForValidationPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::RespawnPacket(_) => {
                <<V2225 as ProtoVersionPackets>::RespawnPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ScriptMessagePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ScriptMessagePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SendPartyDestinationCookiePacket(_) => {
                <<V2225 as ProtoVersionPackets>::SendPartyDestinationCookiePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerBoundCursorItemDragPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerBoundCursorItemDragPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerBoundDataDrivenClosedPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerBoundDataDrivenClosedPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerBoundDataStorePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerBoundDataStorePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerBoundDiagnosticsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerBoundDiagnosticsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerBoundLoadingScreenPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerBoundLoadingScreenPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerBoundMatchmakingCancelPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerBoundMatchmakingCancelPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerBoundPackSettingChangePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerBoundPackSettingChangePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerBoundRegisterAudioContentPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerBoundRegisterAudioContentPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerBoundStonecutterSetRecipePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerBoundStonecutterSetRecipePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerPlayerPostMovePositionPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerPlayerPostMovePositionPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerPresenceInfoPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerPresenceInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerSettingsRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerSettingsRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerSettingsResponsePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerSettingsResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerStatsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerStatsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerStoreInfoPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerStoreInfoPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ServerToClientHandshakePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ServerToClientHandshakePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetActorDataPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetActorDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetActorLinkPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetActorLinkPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetActorMotionPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetActorMotionPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetCommandsEnabledPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetCommandsEnabledPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetDefaultGameTypePacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetDefaultGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetDifficultyPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetDifficultyPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetDisplayObjectivePacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetDisplayObjectivePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetHealthPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetHealthPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetHudPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetHudPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetLastHurtByPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetLastHurtByPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetLocalPlayerAsInitializedPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetLocalPlayerAsInitializedPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetPassengerOfBlockPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetPassengerOfBlockPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetPlayerFurnaceOptionsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetPlayerFurnaceOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetPlayerGameTypePacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetPlayerGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetPlayerInventoryOptionsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetPlayerInventoryOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetScorePacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetScorePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetScoreboardIdentityPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetScoreboardIdentityPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetSpawnPositionPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetSpawnPositionPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetTimePacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetTimePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SetTitlePacket(_) => {
                <<V2225 as ProtoVersionPackets>::SetTitlePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SettingsCommandPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SettingsCommandPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ShowCreditsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ShowCreditsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ShowProfilePacket(_) => {
                <<V2225 as ProtoVersionPackets>::ShowProfilePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ShowStoreOfferPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ShowStoreOfferPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SimpleEventPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SimpleEventPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SimulationTypePacket(_) => {
                <<V2225 as ProtoVersionPackets>::SimulationTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SpawnExperienceOrbPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SpawnExperienceOrbPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SpawnParticleEffectPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SpawnParticleEffectPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::StartGamePacket(_) => {
                <<V2225 as ProtoVersionPackets>::StartGamePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::StopSoundPacket(_) => {
                <<V2225 as ProtoVersionPackets>::StopSoundPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::StructureBlockUpdatePacket(_) => {
                <<V2225 as ProtoVersionPackets>::StructureBlockUpdatePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::StructureDataRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::StructureDataRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::StructureDataResponsePacket(_) => {
                <<V2225 as ProtoVersionPackets>::StructureDataResponsePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SubChunkPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SubChunkPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SubChunkRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SubChunkRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SubClientLoginPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SubClientLoginPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SyncActorPropertyPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SyncActorPropertyPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::SyncWorldClocksPacket(_) => {
                <<V2225 as ProtoVersionPackets>::SyncWorldClocksPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::TakeItemActorPacket(_) => {
                <<V2225 as ProtoVersionPackets>::TakeItemActorPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::TextPacket(_) => {
                <<V2225 as ProtoVersionPackets>::TextPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::TickingAreaLoadStatusPacket(_) => {
                <<V2225 as ProtoVersionPackets>::TickingAreaLoadStatusPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::ToastRequestPacket(_) => {
                <<V2225 as ProtoVersionPackets>::ToastRequestPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::TransferPlayerPacket(_) => {
                <<V2225 as ProtoVersionPackets>::TransferPlayerPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::TrimDataPacket(_) => {
                <<V2225 as ProtoVersionPackets>::TrimDataPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UnlockedRecipesPacket(_) => {
                <<V2225 as ProtoVersionPackets>::UnlockedRecipesPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UpdateAbilitiesPacket(_) => {
                <<V2225 as ProtoVersionPackets>::UpdateAbilitiesPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UpdateAdventureSettingsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::UpdateAdventureSettingsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UpdateAttributesPacket(_) => {
                <<V2225 as ProtoVersionPackets>::UpdateAttributesPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UpdateBlockPacket(_) => {
                <<V2225 as ProtoVersionPackets>::UpdateBlockPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UpdateBlockSyncedPacket(_) => {
                <<V2225 as ProtoVersionPackets>::UpdateBlockSyncedPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UpdateClientInputLocksPacket(_) => {
                <<V2225 as ProtoVersionPackets>::UpdateClientInputLocksPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UpdateClientOptionsPacket(_) => {
                <<V2225 as ProtoVersionPackets>::UpdateClientOptionsPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UpdateEquipPacket(_) => {
                <<V2225 as ProtoVersionPackets>::UpdateEquipPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UpdatePlayerGameTypePacket(_) => {
                <<V2225 as ProtoVersionPackets>::UpdatePlayerGameTypePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UpdateSoftEnumPacket(_) => {
                <<V2225 as ProtoVersionPackets>::UpdateSoftEnumPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UpdateSubChunkBlocksPacket(_) => {
                <<V2225 as ProtoVersionPackets>::UpdateSubChunkBlocksPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::UpdateTradePacket(_) => {
                <<V2225 as ProtoVersionPackets>::UpdateTradePacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::VoxelShapesPacket(_) => {
                <<V2225 as ProtoVersionPackets>::VoxelShapesPacket as nexus_protocol_codec::Packet>::ID
            }
            V2225::Unknown(pk) => pk.id,
        }
    }
}
impl ProtoVersionPackets for V2225 {
    type ActorEventPacket = nexus_protocol_v975::packets::ActorEventPacket<Self>;
    type ActorPickRequestPacket = nexus_protocol_v662::packets::ActorPickRequestPacket;
    type AddActorPacket = crate::packets::AddActorPacket<Self>;
    type AddBehaviourTreePacket = nexus_protocol_v662::packets::AddBehaviourTreePacket;
    type AddItemActorPacket = nexus_protocol_v662::packets::AddItemActorPacket<Self>;
    type AddPaintingPacket = nexus_protocol_v662::packets::AddPaintingPacket<Self>;
    type AddPlayerPacket = crate::packets::AddPlayerPacket<Self>;
    type AddVolumeEntityPacket = nexus_protocol_v662::packets::AddVolumeEntityPacket<Self>;
    type AgentActionEventPacket =
        nexus_protocol_v662::packets::AgentActionEventPacket<Self>;
    type AgentAnimationPacket = nexus_protocol_v662::packets::AgentAnimationPacket<Self>;
    type AnimateEntityPacket = nexus_protocol_v662::packets::AnimateEntityPacket<Self>;
    type AnimatePacket = crate::packets::AnimatePacket<Self>;
    type AnvilDamagePacket = nexus_protocol_v2168::packets::AnvilDamagePacket<Self>;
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
    type BossEventPacket = nexus_protocol_v2193::packets::BossEventPacket<Self>;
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
        nexus_protocol_v2168::packets::ClientBoundMapItemDataPacket<Self>;
    type ClientBoundMatchmakingStatePacket = crate::packets::ClientBoundMatchmakingStatePacket;
    type ClientBoundMusicPlaybackFailurePacket = ();
    type ClientBoundOnlineMusicPlaybackResponsePacket = ();
    type ClientBoundPlayAudioContentPacket =
        crate::packets::ClientBoundPlayAudioContentPacket<Self>;
    type ClientBoundStonecutterSetRecipePacket =
        crate::packets::ClientBoundStonecutterSetRecipePacket<Self>;
    type ClientBoundTextureShiftPacket =
        nexus_protocol_v924::packets::ClientBoundTextureShiftPacket;
    type ClientBoundUpdateSoundDataPacket = crate::packets::ClientBoundUpdateSoundDataPacket<Self>;
    type ClientCacheBlobStatusPacket =
        nexus_protocol_v1001::packets::ClientCacheBlobStatusPacket;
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
    type CraftingDataPacket = nexus_protocol_v2168::packets::CraftingDataPacket<Self>;
    type CreatePhotoPacket = nexus_protocol_v662::packets::CreatePhotoPacket;
    type CreativeContentPacket =
        nexus_protocol_v2168::packets::CreativeContentPacket<Self>;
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
        nexus_protocol_v1001::packets::GraphicsParameterOverridePacket;
    type GuiDataPickItemPacket = nexus_protocol_v662::packets::GuiDataPickItemPacket;
    type HurtArmorPacket = nexus_protocol_v662::packets::HurtArmorPacket;
    type InteractPacket = nexus_protocol_v898::packets::InteractPacket<Self>;
    type InventoryContentPacket =
        nexus_protocol_v1001::packets::InventoryContentPacket<Self>;
    type InventorySlotPacket = nexus_protocol_v975::packets::InventorySlotPacket<Self>;
    type InventoryTransactionPacket =
        nexus_protocol_v2193::packets::InventoryTransactionPacket<Self>;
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
    type LevelChunkPacket = crate::packets::LevelChunkPacket<Self>;
    type LevelEventGenericPacket =
        nexus_protocol_v662::packets::LevelEventGenericPacket<Self>;
    type LevelEventPacket = nexus_protocol_v662::packets::LevelEventPacket;
    type LevelSoundEventPacket = nexus_protocol_v1001::packets::LevelSoundEventPacket;
    type LevelSoundEventV1Packet = ();
    type LevelSoundEventV2Packet = ();
    type LocatorBarPacket = nexus_protocol_v975::packets::LocatorBarPacket;
    type LoginPacket = nexus_protocol_v662::packets::LoginPacket;
    type MapCreateLockedCopyPacket =
        nexus_protocol_v662::packets::MapCreateLockedCopyPacket<Self>;
    type MapInfoRequestPacket = nexus_protocol_v662::packets::MapInfoRequestPacket<Self>;
    type MobArmorEquipmentPacket =
        nexus_protocol_v1001::packets::MobArmorEquipmentPacket<Self>;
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
    type MovePlayerPacket = nexus_protocol_v2168::packets::MovePlayerPacket<Self>;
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
        nexus_protocol_v1001::packets::PartyDestinationCookieResponsePacket;
    type PassengerJumpPacket = ();
    type PhotoTransferPacket = nexus_protocol_v662::packets::PhotoTransferPacket<Self>;
    type PlaySoundPacket = nexus_protocol_v2193::packets::PlaySoundPacket<Self>;
    type PlayStatusPacket = nexus_protocol_v662::packets::PlayStatusPacket<Self>;
    type PlayerActionPacket = nexus_protocol_v662::packets::PlayerActionPacket<Self>;
    type PlayerArmorDamagePacket = nexus_protocol_v844::packets::PlayerArmorDamagePacket;
    type PlayerAuthInputPacket =
        nexus_protocol_v2193::packets::PlayerAuthInputPacket<Self>;
    type PlayerEnchantOptionsPacket =
        nexus_protocol_v662::packets::PlayerEnchantOptionsPacket<Self>;
    type PlayerFogPacket = nexus_protocol_v662::packets::PlayerFogPacket;
    type PlayerHotbarPacket = nexus_protocol_v662::packets::PlayerHotbarPacket<Self>;
    type PlayerInputPacket = ();
    type PlayerListPacket = crate::packets::PlayerListPacket<Self>;
    type PlayerLocationPacket = nexus_protocol_v2168::packets::PlayerLocationPacket;
    type PlayerSkinPacket = nexus_protocol_v2168::packets::PlayerSkinPacket<Self>;
    type PlayerStartItemCooldownPacket =
        nexus_protocol_v662::packets::PlayerStartItemCooldownPacket;
    type PlayerToggleArmorVisibilityRequestPacket = ();
    type PlayerToggleCrafterSlotRequestPacket =
        nexus_protocol_v662::packets::PlayerToggleCrafterSlotRequestPacket;
    type PlayerUpdateEntityOverridesPacket =
        nexus_protocol_v2168::packets::PlayerUpdateEntityOverridesPacket<Self>;
    type PlayerVideoCapturePacket = nexus_protocol_v786::packets::PlayerVideoCapturePacket;
    type PositionTrackingDBClientRequestPacket =
        nexus_protocol_v662::packets::PositionTrackingDBClientRequestPacket<Self>;
    type PositionTrackingDBServerBroadcastPacket =
        nexus_protocol_v662::packets::PositionTrackingDBServerBroadcastPacket<Self>;
    type PurchaseReceiptPacket = nexus_protocol_v662::packets::PurchaseReceiptPacket;
    type RecordStartedPacket = nexus_protocol_v2193::packets::RecordStartedPacket<Self>;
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
        nexus_protocol_v2168::packets::ResourcePackClientResponsePacket;
    type ResourcePackDataInfoPacket =
        nexus_protocol_v662::packets::ResourcePackDataInfoPacket<Self>;
    type ResourcePackStackPacket =
        nexus_protocol_v898::packets::ResourcePackStackPacket<Self>;
    type ResourcePacksInfoPacket = nexus_protocol_v2168::packets::ResourcePacksInfoPacket;
    type ResourcePacksReadyForValidationPacket =
        nexus_protocol_v944::packets::ResourcePacksReadyForValidationPacket;
    type RespawnPacket = nexus_protocol_v662::packets::RespawnPacket<Self>;
    type ScriptMessagePacket = nexus_protocol_v662::packets::ScriptMessagePacket;
    type SendPartyDestinationCookiePacket =
        nexus_protocol_v1001::packets::SendPartyDestinationCookiePacket;
    type ServerBoundCursorItemDragPacket = crate::packets::ServerBoundCursorItemDragPacket;
    type ServerBoundDataDrivenClosedPacket =
        nexus_protocol_v944::packets::ServerBoundDataDrivenClosedPacket;
    type ServerBoundDataStorePacket =
        nexus_protocol_v924::packets::ServerBoundDataStorePacket;
    type ServerBoundDiagnosticsPacket = crate::packets::ServerBoundDiagnosticsPacket;
    type ServerBoundLoadingScreenPacket =
        nexus_protocol_v712::packets::ServerBoundLoadingScreenPacket;
    type ServerBoundMatchmakingCancelPacket = crate::packets::ServerBoundMatchmakingCancelPacket;
    type ServerBoundPackSettingChangePacket =
        nexus_protocol_v2193::packets::ServerBoundPackSettingChangePacket;
    type ServerBoundRegisterAudioContentPacket =
        crate::packets::ServerBoundRegisterAudioContentPacket<Self>;
    type ServerBoundRequestOnlineMusicPlaybackPacket = ();
    type ServerBoundStonecutterSetRecipePacket =
        crate::packets::ServerBoundStonecutterSetRecipePacket;
    type ServerPlayerPostMovePositionPacket =
        nexus_protocol_v662::packets::ServerPlayerPostMovePositionPacket;
    type ServerPresenceInfoPacket =
        nexus_protocol_v2168::packets::ServerPresenceInfoPacket;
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
    type SetPassengerOfBlockPacket = crate::packets::SetPassengerOfBlockPacket<Self>;
    type SetPlayerFurnaceOptionsPacket =
        nexus_protocol_v2193::packets::SetPlayerFurnaceOptionsPacket;
    type SetPlayerGameTypePacket =
        nexus_protocol_v662::packets::SetPlayerGameTypePacket<Self>;
    type SetPlayerInventoryOptionsPacket =
        nexus_protocol_v662::packets::SetPlayerInventoryOptionsPacket<Self>;
    type SetScorePacket = nexus_protocol_v2168::packets::SetScorePacket<Self>;
    type SetScoreboardIdentityPacket =
        nexus_protocol_v2168::packets::SetScoreboardIdentityPacket<Self>;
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
    type StartGamePacket = nexus_protocol_v2168::packets::StartGamePacket<Self>;
    type StopSoundPacket = nexus_protocol_v712::packets::StopSoundPacket;
    type StructureBlockUpdatePacket =
        nexus_protocol_v662::packets::StructureBlockUpdatePacket<Self>;
    type StructureDataRequestPacket =
        nexus_protocol_v662::packets::StructureDataRequestPacket<Self>;
    type StructureDataResponsePacket =
        nexus_protocol_v662::packets::StructureDataResponsePacket<Self>;
    type SubChunkPacket = nexus_protocol_v2193::packets::SubChunkPacket<Self>;
    type SubChunkRequestPacket =
        nexus_protocol_v1001::packets::SubChunkRequestPacket<Self>;
    type SubClientLoginPacket = nexus_protocol_v662::packets::SubClientLoginPacket;
    type SyncActorPropertyPacket = nexus_protocol_v662::packets::SyncActorPropertyPacket;
    type SyncWorldClocksPacket = nexus_protocol_v944::packets::SyncWorldClocksPacket;
    type TakeItemActorPacket = nexus_protocol_v662::packets::TakeItemActorPacket<Self>;
    type TextPacket = nexus_protocol_v898::packets::TextPacket<Self>;
    type TickSyncPacket = ();
    type TickingAreaLoadStatusPacket =
        nexus_protocol_v662::packets::TickingAreaLoadStatusPacket;
    type ToastRequestPacket = nexus_protocol_v662::packets::ToastRequestPacket;
    type TransferPlayerPacket = nexus_protocol_v2168::packets::TransferPlayerPacket<Self>;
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
impl ProtoVersionTypes for V2225 {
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
    type BiomeNoiseGradientSurfaceData =
        nexus_protocol_v1001::types::BiomeNoiseGradientSurfaceData;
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
    type CameraPreset = nexus_protocol_v2193::types::CameraPreset<Self>;
    type CameraPresets = nexus_protocol_v662::types::CameraPresets<Self>;
    type CameraSplineInstruction =
        nexus_protocol_v944::types::CameraSplineInstruction<Self>;
    type ChunkPos = nexus_protocol_v662::types::ChunkPos;
    type Color = nexus_protocol_v800::types::Color;
    type CommandOriginData = nexus_protocol_v898::types::CommandOriginData<Self>;
    type ContainerMixDataEntry = nexus_protocol_v662::types::ContainerMixDataEntry;
    type CraftingDataEntry = nexus_protocol_v662::types::CraftingDataEntry<Self>;
    type CraftingRecipeIngredient = nexus_protocol_v2168::types::CraftingRecipeIngredient;
    type DataItem = nexus_protocol_v662::types::DataItem<Self>;
    type DebugShape = crate::types::DebugShape<Self>;
    type DimensionDefinitionGroup = crate::types::DimensionDefinitionGroup;
    type EduSharedUriResource = nexus_protocol_v662::types::EduSharedUriResource;
    type EducationLevelSettings = nexus_protocol_v662::types::EducationLevelSettings;
    type EntityNetID = nexus_protocol_v662::types::EntityNetID;
    type Experiments = nexus_protocol_v662::types::Experiments;
    type FullContainerName = nexus_protocol_v729::types::FullContainerName<Self>;
    type GameRulesChangedPacketData =
        nexus_protocol_v844::types::GameRulesChangedPacketData;
    type GatheringsConfig = nexus_protocol_v2168::types::GatheringsConfig;
    type InventoryAction = nexus_protocol_v1001::types::InventoryAction<Self>;
    type InventorySource = nexus_protocol_v2193::types::InventorySource;
    type InventoryTransaction = nexus_protocol_v662::types::InventoryTransaction<Self>;
    type ItemData = nexus_protocol_v662::types::ItemData;
    type ItemEnchants = nexus_protocol_v662::types::ItemEnchants<Self>;
    type ItemReleaseTransactionData = crate::types::ItemReleaseTransactionData<Self>;
    type ItemStackRequestNetworkItemInstanceDescriptor =
        nexus_protocol_v2168::types::ItemStackRequestNetworkItemInstanceDescriptor<Self>;
    type ItemStackRequestSlotInfo =
        nexus_protocol_v2168::types::ItemStackRequestSlotInfo<Self>;
    type ItemStackResponseContainerInfo =
        nexus_protocol_v712::types::ItemStackResponseContainerInfo<Self>;
    type ItemStackResponseInfo = nexus_protocol_v2193::types::ItemStackResponseInfo<Self>;
    type ItemStackResponseSlotInfo =
        nexus_protocol_v2193::types::ItemStackResponseSlotInfo<Self>;
    type ItemUseOnEntityTransactionData = crate::types::ItemUseOnEntityTransactionData<Self>;
    type ItemUseTransactionData =
        nexus_protocol_v2193::types::ItemUseTransactionData<Self>;
    type LevelSettings = crate::types::LevelSettings<Self>;
    type MapDecoration = nexus_protocol_v2168::types::MapDecoration;
    type MapItemTrackedActorUniqueID =
        nexus_protocol_v2168::types::MapItemTrackedActorUniqueID<Self>;
    type MaterialReducerDataEntry = nexus_protocol_v662::types::MaterialReducerDataEntry;
    type MolangVariableMap = nexus_protocol_v662::types::MolangVariableMap;
    type MoveActorAbsoluteData = nexus_protocol_v662::types::MoveActorAbsoluteData<Self>;
    type MoveActorDeltaData = nexus_protocol_v2193::types::MoveActorDeltaData<Self>;
    type MovePlayerTeleportData = nexus_protocol_v2168::types::MovePlayerTeleportData;
    type MultiRecipe = nexus_protocol_v2168::types::MultiRecipe;
    type NetworkBlockPosition = nexus_protocol_v944::types::NetworkBlockPosition;
    type NetworkItemInstanceDescriptor =
        nexus_protocol_v2168::types::NetworkItemInstanceDescriptor;
    type NetworkItemStackDescriptor =
        nexus_protocol_v2168::types::NetworkItemStackDescriptor;
    type NetworkItemStackDescriptorV2 =
        nexus_protocol_v2168::types::NetworkItemStackDescriptorV2;
    type NetworkPermissions = nexus_protocol_v662::types::NetworkPermissions;
    type PackedItemUseLegacyInventoryTransaction =
        nexus_protocol_v2193::types::PackedItemUseLegacyInventoryTransaction<Self>;
    type PassengerOfBlockArguments = crate::types::PassengerOfBlockArguments<Self>;
    type PlayerBlockActionData = nexus_protocol_v2168::types::PlayerBlockActionData<Self>;
    type PositionTrackingId = nexus_protocol_v662::types::PositionTrackingId;
    type PotionMixDataEntry = nexus_protocol_v662::types::PotionMixDataEntry;
    type PropertySyncData = nexus_protocol_v662::types::PropertySyncData;
    type RecipeIngredient = nexus_protocol_v2168::types::RecipeIngredient<Self>;
    type RecipeUnlockingRequirement =
        nexus_protocol_v2168::types::RecipeUnlockingRequirement<Self>;
    type RedactableString = nexus_protocol_v2168::types::RedactableString;
    type ScoreboardId = nexus_protocol_v662::types::ScoreboardId;
    type SerializedAbilitiesData =
        nexus_protocol_v776::types::SerializedAbilitiesData<Self>;
    type SerializedSkin = crate::types::SerializedSkin<Self>;
    type ShapedRecipe = nexus_protocol_v2168::types::ShapedRecipe<Self>;
    type ShapelessRecipe = nexus_protocol_v2168::types::ShapelessRecipe<Self>;
    type ShulkerBoxRecipe = nexus_protocol_v748::types::ShulkerBoxRecipe<Self>;
    type SignedAudioContent = crate::types::SignedAudioContent;
    type SmithingTransformRecipe =
        nexus_protocol_v2168::types::SmithingTransformRecipe<Self>;
    type SmithingTrimRecipe = nexus_protocol_v2168::types::SmithingTrimRecipe<Self>;
    type SoundData = crate::types::SoundData;
    type SpawnSettings = nexus_protocol_v662::types::SpawnSettings<Self>;
    type StructureEditorData = nexus_protocol_v2168::types::StructureEditorData<Self>;
    type StructureSettings = nexus_protocol_v662::types::StructureSettings<Self>;
    type SubChunkPos = nexus_protocol_v2168::types::SubChunkPos;
    type SubChunkPosOffset = nexus_protocol_v662::types::SubChunkPosOffset;
    type SyncedPlayerMovementSettings =
        nexus_protocol_v818::types::SyncedPlayerMovementSettings;
    type WebSocketPacketData = nexus_protocol_v662::types::WebSocketPacketData;
}
impl ProtoVersionEnums for V2225 {
    type AbilitiesIndex = nexus_protocol_v776::enums::AbilitiesIndex;
    type ActorBlockSyncMessageID = nexus_protocol_v662::enums::ActorBlockSyncMessageID;
    type ActorDamageCause = nexus_protocol_v662::enums::ActorDamageCause;
    type ActorDataIDs = nexus_protocol_v924::enums::ActorDataIDs;
    type ActorEvent = nexus_protocol_v975::enums::ActorEvent;
    type ActorFlags = nexus_protocol_v2168::enums::ActorFlags;
    type ActorLinkType = nexus_protocol_v662::enums::ActorLinkType;
    type ActorType = nexus_protocol_v662::enums::ActorType;
    type AgentActionType = nexus_protocol_v662::enums::AgentActionType;
    type AimAssistAction = nexus_protocol_v729::enums::AimAssistAction;
    type AnimatedTextureType = nexus_protocol_v2168::enums::AnimatedTextureType;
    type AnimationExpression = nexus_protocol_v2168::enums::AnimationExpression;
    type AnimationMode = nexus_protocol_v662::enums::AnimationMode;
    type ArmSizeType = nexus_protocol_v2168::enums::ArmSizeType;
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
    type ContainerEnumName = crate::enums::ContainerEnumName;
    type ContainerID = nexus_protocol_v662::enums::ContainerID;
    type ContainerType = crate::enums::ContainerType;
    type ControlScheme = nexus_protocol_v800::enums::ControlScheme;
    type CraftingDataEntryType = nexus_protocol_v662::enums::CraftingDataEntryType<Self>;
    type DataItemType = nexus_protocol_v2168::enums::DataItemType<Self>;
    type Difficulty = nexus_protocol_v662::enums::Difficulty;
    type EasingType = nexus_protocol_v662::enums::EasingType;
    type EditorWorldType = nexus_protocol_v662::enums::EditorWorldType;
    type EducationEditionOffer = nexus_protocol_v2168::enums::EducationEditionOffer;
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
    type ItemDescriptorType = nexus_protocol_v2168::enums::ItemDescriptorType;
    type ItemReleaseInventoryTransactionType =
        nexus_protocol_v662::enums::ItemReleaseInventoryTransactionType;
    type ItemStackNetResult = nexus_protocol_v2168::enums::ItemStackNetResult;
    type ItemStackRequestActionType = crate::enums::ItemStackRequestActionType<Self>;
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
    type MovementEffectType = nexus_protocol_v1001::enums::MovementEffectType;
    type MultiplayerSettingsPacketType =
        nexus_protocol_v662::enums::MultiplayerSettingsPacketType;
    type NewInteractionModel = nexus_protocol_v2168::enums::NewInteractionModel;
    type ObjectiveSortOrder = nexus_protocol_v662::enums::ObjectiveSortOrder;
    type POIBlockInteractionType = nexus_protocol_v662::enums::POIBlockInteractionType;
    type PackType = nexus_protocol_v662::enums::PackType;
    type PacketCompressionAlgorithm =
        nexus_protocol_v662::enums::PacketCompressionAlgorithm;
    type PacketViolationSeverity = nexus_protocol_v662::enums::PacketViolationSeverity;
    type PacketViolationType = nexus_protocol_v662::enums::PacketViolationType;
    type ParticleType = nexus_protocol_v2168::enums::ParticleType;
    type PersonaPieceType = crate::enums::PersonaPieceType;
    type PhotoType = nexus_protocol_v662::enums::PhotoType;
    type PlayStatus = nexus_protocol_v662::enums::PlayStatus;
    type PlayerAuthInputData = nexus_protocol_v2168::enums::PlayerAuthInputData;
    type PlayerPermissionLevel = nexus_protocol_v662::enums::PlayerPermissionLevel;
    type PlayerPositionMode = nexus_protocol_v2168::enums::PlayerPositionMode;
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
    type StructureRedstoneSaveMode =
        nexus_protocol_v2168::enums::StructureRedstoneSaveMode;
    type StructureTemplateRequestOperation =
        nexus_protocol_v662::enums::StructureTemplateRequestOperation;
    type StructureTemplateResponseType =
        nexus_protocol_v662::enums::StructureTemplateResponseType;
    type TeleportationCause = nexus_protocol_v662::enums::TeleportationCause;
    type TextPacketType = nexus_protocol_v924::enums::TextPacketType;
    type TextProcessingEventOrigin = nexus_protocol_v662::enums::TextProcessingEventOrigin;
    type UIProfile = nexus_protocol_v662::enums::UIProfile;
}
impl ProtoVersion for V2225 {
    const PROTOCOL_VERSION: u32 = 2225u32;
    const PROTOCOL_BRANCH: &str = "r/26_u6";
    const GAME_VERSION: &str = "1.26.60";
    const RAKNET_VERSION: u8 = 11u8;
}
#[cfg(feature = "packet-dyn")]
impl AsRef<dyn nexus_protocol_codec::PacketDyn> for V2225 {
    fn as_ref(&self) -> &dyn nexus_protocol_codec::PacketDyn {
        match self {
            V2225::ActorEventPacket(pk) => pk.as_ref(),
            V2225::ActorPickRequestPacket(pk) => pk.as_ref(),
            V2225::AddActorPacket(pk) => pk.as_ref(),
            V2225::AddBehaviourTreePacket(pk) => pk.as_ref(),
            V2225::AddItemActorPacket(pk) => pk.as_ref(),
            V2225::AddPaintingPacket(pk) => pk.as_ref(),
            V2225::AddPlayerPacket(pk) => pk.as_ref(),
            V2225::AddVolumeEntityPacket(pk) => pk.as_ref(),
            V2225::AgentActionEventPacket(pk) => pk.as_ref(),
            V2225::AgentAnimationPacket(pk) => pk.as_ref(),
            V2225::AnimateEntityPacket(pk) => pk.as_ref(),
            V2225::AnimatePacket(pk) => pk.as_ref(),
            V2225::AnvilDamagePacket(pk) => pk.as_ref(),
            V2225::AutomationClientConnectPacket(pk) => pk.as_ref(),
            V2225::AvailableActorIdentifiersPacket(pk) => pk.as_ref(),
            V2225::AvailableCommandsPacket(pk) => pk.as_ref(),
            V2225::AwardAchievementPacket(pk) => pk.as_ref(),
            V2225::BiomeDefinitionListPacket(pk) => pk.as_ref(),
            V2225::BlockActorDataPacket(pk) => pk.as_ref(),
            V2225::BlockEventPacket(pk) => pk.as_ref(),
            V2225::BlockPickRequestPacket(pk) => pk.as_ref(),
            V2225::BookEditPacket(pk) => pk.as_ref(),
            V2225::BossEventPacket(pk) => pk.as_ref(),
            V2225::CameraAimAssistActorPriorityPacket(pk) => pk.as_ref(),
            V2225::CameraAimAssistInstructionPacket(pk) => pk.as_ref(),
            V2225::CameraAimAssistPacket(pk) => pk.as_ref(),
            V2225::CameraAimAssistPresetsPacket(pk) => pk.as_ref(),
            V2225::CameraInstructionPacket(pk) => pk.as_ref(),
            V2225::CameraPacket(pk) => pk.as_ref(),
            V2225::CameraPresetsPacket(pk) => pk.as_ref(),
            V2225::CameraShakePacket(pk) => pk.as_ref(),
            V2225::CameraSplinePacket(pk) => pk.as_ref(),
            V2225::ChangeDimensionPacket(pk) => pk.as_ref(),
            V2225::ChangeMobPropertyPacket(pk) => pk.as_ref(),
            V2225::ChunkRadiusUpdatedPacket(pk) => pk.as_ref(),
            V2225::ClientBoundAttributeLayerSyncPacket(pk) => pk.as_ref(),
            V2225::ClientBoundCloseFormPacket(pk) => pk.as_ref(),
            V2225::ClientBoundControlSchemeSetPacket(pk) => pk.as_ref(),
            V2225::ClientBoundDataDrivenUICloseScreenPacket(pk) => pk.as_ref(),
            V2225::ClientBoundDataDrivenUIReloadPacket(pk) => pk.as_ref(),
            V2225::ClientBoundDataDrivenUIShowScreenPacket(pk) => pk.as_ref(),
            V2225::ClientBoundDataStorePacket(pk) => pk.as_ref(),
            V2225::ClientBoundDebugRendererPacket(pk) => pk.as_ref(),
            V2225::ClientBoundMapItemDataPacket(pk) => pk.as_ref(),
            V2225::ClientBoundMatchmakingStatePacket(pk) => pk.as_ref(),
            V2225::ClientBoundPlayAudioContentPacket(pk) => pk.as_ref(),
            V2225::ClientBoundStonecutterSetRecipePacket(pk) => pk.as_ref(),
            V2225::ClientBoundTextureShiftPacket(pk) => pk.as_ref(),
            V2225::ClientBoundUpdateSoundDataPacket(pk) => pk.as_ref(),
            V2225::ClientCacheBlobStatusPacket(pk) => pk.as_ref(),
            V2225::ClientCacheMissResponsePacket(pk) => pk.as_ref(),
            V2225::ClientCacheStatusPacket(pk) => pk.as_ref(),
            V2225::ClientToServerHandshakePacket(pk) => pk.as_ref(),
            V2225::CodeBuilderPacket(pk) => pk.as_ref(),
            V2225::CodeBuilderSourcePacket(pk) => pk.as_ref(),
            V2225::CommandBlockUpdatePacket(pk) => pk.as_ref(),
            V2225::CommandOutputPacket(pk) => pk.as_ref(),
            V2225::CommandRequestPacket(pk) => pk.as_ref(),
            V2225::CompletedUsingItemPacket(pk) => pk.as_ref(),
            V2225::ContainerClosePacket(pk) => pk.as_ref(),
            V2225::ContainerOpenPacket(pk) => pk.as_ref(),
            V2225::ContainerRegistryCleanupPacket(pk) => pk.as_ref(),
            V2225::ContainerSetDataPacket(pk) => pk.as_ref(),
            V2225::CorrectPlayerMovePredictionPacket(pk) => pk.as_ref(),
            V2225::CraftingDataPacket(pk) => pk.as_ref(),
            V2225::CreatePhotoPacket(pk) => pk.as_ref(),
            V2225::CreativeContentPacket(pk) => pk.as_ref(),
            V2225::CurrentStructureFeaturePacket(pk) => pk.as_ref(),
            V2225::DeathInfoPacket(pk) => pk.as_ref(),
            V2225::DebugDrawerPacket(pk) => pk.as_ref(),
            V2225::DebugInfoPacket(pk) => pk.as_ref(),
            V2225::DimensionDataPacket(pk) => pk.as_ref(),
            V2225::DisconnectPacket(pk) => pk.as_ref(),
            V2225::EditorNetworkPacket(pk) => pk.as_ref(),
            V2225::EduUriResourcePacket(pk) => pk.as_ref(),
            V2225::EducationSettingsPacket(pk) => pk.as_ref(),
            V2225::EmoteListPacket(pk) => pk.as_ref(),
            V2225::EmotePacket(pk) => pk.as_ref(),
            V2225::FeatureRegistryPacket(pk) => pk.as_ref(),
            V2225::GameRulesChangedPacket(pk) => pk.as_ref(),
            V2225::GameTestRequestPacket(pk) => pk.as_ref(),
            V2225::GameTestResultsPacket(pk) => pk.as_ref(),
            V2225::GraphicsParameterOverridePacket(pk) => pk.as_ref(),
            V2225::GuiDataPickItemPacket(pk) => pk.as_ref(),
            V2225::HurtArmorPacket(pk) => pk.as_ref(),
            V2225::InteractPacket(pk) => pk.as_ref(),
            V2225::InventoryContentPacket(pk) => pk.as_ref(),
            V2225::InventorySlotPacket(pk) => pk.as_ref(),
            V2225::InventoryTransactionPacket(pk) => pk.as_ref(),
            V2225::ItemComponentPacket(pk) => pk.as_ref(),
            V2225::ItemStackRequestPacket(pk) => pk.as_ref(),
            V2225::ItemStackResponsePacket(pk) => pk.as_ref(),
            V2225::JigsawStructureDataPacket(pk) => pk.as_ref(),
            V2225::LabTablePacket(pk) => pk.as_ref(),
            V2225::LecternUpdatePacket(pk) => pk.as_ref(),
            V2225::LegacyTelemetryEventPacket(pk) => pk.as_ref(),
            V2225::LessonProgressPacket(pk) => pk.as_ref(),
            V2225::LevelChunkPacket(pk) => pk.as_ref(),
            V2225::LevelEventGenericPacket(pk) => pk.as_ref(),
            V2225::LevelEventPacket(pk) => pk.as_ref(),
            V2225::LevelSoundEventPacket(pk) => pk.as_ref(),
            V2225::LocatorBarPacket(pk) => pk.as_ref(),
            V2225::LoginPacket(pk) => pk.as_ref(),
            V2225::MapCreateLockedCopyPacket(pk) => pk.as_ref(),
            V2225::MapInfoRequestPacket(pk) => pk.as_ref(),
            V2225::MobArmorEquipmentPacket(pk) => pk.as_ref(),
            V2225::MobEffectPacket(pk) => pk.as_ref(),
            V2225::MobEquipmentPacket(pk) => pk.as_ref(),
            V2225::ModalFormRequestPacket(pk) => pk.as_ref(),
            V2225::ModalFormResponsePacket(pk) => pk.as_ref(),
            V2225::MotionPredictionHintsPacket(pk) => pk.as_ref(),
            V2225::MoveActorAbsolutePacket(pk) => pk.as_ref(),
            V2225::MoveActorDeltaPacket(pk) => pk.as_ref(),
            V2225::MovePlayerPacket(pk) => pk.as_ref(),
            V2225::MovementEffectPacket(pk) => pk.as_ref(),
            V2225::MovementPredictionSyncPacket(pk) => pk.as_ref(),
            V2225::MultiplayerSettingsPacket(pk) => pk.as_ref(),
            V2225::NetworkChunkPublisherUpdatePacket(pk) => pk.as_ref(),
            V2225::NetworkSettingsPacket(pk) => pk.as_ref(),
            V2225::NetworkStackLatencyPacket(pk) => pk.as_ref(),
            V2225::NpcDialoguePacket(pk) => pk.as_ref(),
            V2225::NpcRequestPacket(pk) => pk.as_ref(),
            V2225::OnScreenTextureAnimationPacket(pk) => pk.as_ref(),
            V2225::OpenSignPacket(pk) => pk.as_ref(),
            V2225::PacketViolationWarningPacket(pk) => pk.as_ref(),
            V2225::PartyChangedPacket(pk) => pk.as_ref(),
            V2225::PartyDestinationCookieResponsePacket(pk) => pk.as_ref(),
            V2225::PhotoTransferPacket(pk) => pk.as_ref(),
            V2225::PlaySoundPacket(pk) => pk.as_ref(),
            V2225::PlayStatusPacket(pk) => pk.as_ref(),
            V2225::PlayerActionPacket(pk) => pk.as_ref(),
            V2225::PlayerArmorDamagePacket(pk) => pk.as_ref(),
            V2225::PlayerAuthInputPacket(pk) => pk.as_ref(),
            V2225::PlayerEnchantOptionsPacket(pk) => pk.as_ref(),
            V2225::PlayerFogPacket(pk) => pk.as_ref(),
            V2225::PlayerHotbarPacket(pk) => pk.as_ref(),
            V2225::PlayerListPacket(pk) => pk.as_ref(),
            V2225::PlayerLocationPacket(pk) => pk.as_ref(),
            V2225::PlayerSkinPacket(pk) => pk.as_ref(),
            V2225::PlayerStartItemCooldownPacket(pk) => pk.as_ref(),
            V2225::PlayerToggleCrafterSlotRequestPacket(pk) => pk.as_ref(),
            V2225::PlayerUpdateEntityOverridesPacket(pk) => pk.as_ref(),
            V2225::PlayerVideoCapturePacket(pk) => pk.as_ref(),
            V2225::PositionTrackingDBClientRequestPacket(pk) => pk.as_ref(),
            V2225::PositionTrackingDBServerBroadcastPacket(pk) => pk.as_ref(),
            V2225::PurchaseReceiptPacket(pk) => pk.as_ref(),
            V2225::RecordStartedPacket(pk) => pk.as_ref(),
            V2225::RefreshEntitlementsPacket(pk) => pk.as_ref(),
            V2225::RemoveActorPacket(pk) => pk.as_ref(),
            V2225::RemoveObjectivePacket(pk) => pk.as_ref(),
            V2225::RemoveVolumeEntityPacket(pk) => pk.as_ref(),
            V2225::RequestAbilityPacket(pk) => pk.as_ref(),
            V2225::RequestChunkRadiusPacket(pk) => pk.as_ref(),
            V2225::RequestNetworkSettingsPacket(pk) => pk.as_ref(),
            V2225::RequestPermissionsPacket(pk) => pk.as_ref(),
            V2225::ResourcePackChunkDataPacket(pk) => pk.as_ref(),
            V2225::ResourcePackChunkRequestPacket(pk) => pk.as_ref(),
            V2225::ResourcePackClientResponsePacket(pk) => pk.as_ref(),
            V2225::ResourcePackDataInfoPacket(pk) => pk.as_ref(),
            V2225::ResourcePackStackPacket(pk) => pk.as_ref(),
            V2225::ResourcePacksInfoPacket(pk) => pk.as_ref(),
            V2225::ResourcePacksReadyForValidationPacket(pk) => pk.as_ref(),
            V2225::RespawnPacket(pk) => pk.as_ref(),
            V2225::ScriptMessagePacket(pk) => pk.as_ref(),
            V2225::SendPartyDestinationCookiePacket(pk) => pk.as_ref(),
            V2225::ServerBoundCursorItemDragPacket(pk) => pk.as_ref(),
            V2225::ServerBoundDataDrivenClosedPacket(pk) => pk.as_ref(),
            V2225::ServerBoundDataStorePacket(pk) => pk.as_ref(),
            V2225::ServerBoundDiagnosticsPacket(pk) => pk.as_ref(),
            V2225::ServerBoundLoadingScreenPacket(pk) => pk.as_ref(),
            V2225::ServerBoundMatchmakingCancelPacket(pk) => pk.as_ref(),
            V2225::ServerBoundPackSettingChangePacket(pk) => pk.as_ref(),
            V2225::ServerBoundRegisterAudioContentPacket(pk) => pk.as_ref(),
            V2225::ServerBoundStonecutterSetRecipePacket(pk) => pk.as_ref(),
            V2225::ServerPlayerPostMovePositionPacket(pk) => pk.as_ref(),
            V2225::ServerPresenceInfoPacket(pk) => pk.as_ref(),
            V2225::ServerSettingsRequestPacket(pk) => pk.as_ref(),
            V2225::ServerSettingsResponsePacket(pk) => pk.as_ref(),
            V2225::ServerStatsPacket(pk) => pk.as_ref(),
            V2225::ServerStoreInfoPacket(pk) => pk.as_ref(),
            V2225::ServerToClientHandshakePacket(pk) => pk.as_ref(),
            V2225::SetActorDataPacket(pk) => pk.as_ref(),
            V2225::SetActorLinkPacket(pk) => pk.as_ref(),
            V2225::SetActorMotionPacket(pk) => pk.as_ref(),
            V2225::SetCommandsEnabledPacket(pk) => pk.as_ref(),
            V2225::SetDefaultGameTypePacket(pk) => pk.as_ref(),
            V2225::SetDifficultyPacket(pk) => pk.as_ref(),
            V2225::SetDisplayObjectivePacket(pk) => pk.as_ref(),
            V2225::SetHealthPacket(pk) => pk.as_ref(),
            V2225::SetHudPacket(pk) => pk.as_ref(),
            V2225::SetLastHurtByPacket(pk) => pk.as_ref(),
            V2225::SetLocalPlayerAsInitializedPacket(pk) => pk.as_ref(),
            V2225::SetPassengerOfBlockPacket(pk) => pk.as_ref(),
            V2225::SetPlayerFurnaceOptionsPacket(pk) => pk.as_ref(),
            V2225::SetPlayerGameTypePacket(pk) => pk.as_ref(),
            V2225::SetPlayerInventoryOptionsPacket(pk) => pk.as_ref(),
            V2225::SetScorePacket(pk) => pk.as_ref(),
            V2225::SetScoreboardIdentityPacket(pk) => pk.as_ref(),
            V2225::SetSpawnPositionPacket(pk) => pk.as_ref(),
            V2225::SetTimePacket(pk) => pk.as_ref(),
            V2225::SetTitlePacket(pk) => pk.as_ref(),
            V2225::SettingsCommandPacket(pk) => pk.as_ref(),
            V2225::ShowCreditsPacket(pk) => pk.as_ref(),
            V2225::ShowProfilePacket(pk) => pk.as_ref(),
            V2225::ShowStoreOfferPacket(pk) => pk.as_ref(),
            V2225::SimpleEventPacket(pk) => pk.as_ref(),
            V2225::SimulationTypePacket(pk) => pk.as_ref(),
            V2225::SpawnExperienceOrbPacket(pk) => pk.as_ref(),
            V2225::SpawnParticleEffectPacket(pk) => pk.as_ref(),
            V2225::StartGamePacket(pk) => pk.as_ref(),
            V2225::StopSoundPacket(pk) => pk.as_ref(),
            V2225::StructureBlockUpdatePacket(pk) => pk.as_ref(),
            V2225::StructureDataRequestPacket(pk) => pk.as_ref(),
            V2225::StructureDataResponsePacket(pk) => pk.as_ref(),
            V2225::SubChunkPacket(pk) => pk.as_ref(),
            V2225::SubChunkRequestPacket(pk) => pk.as_ref(),
            V2225::SubClientLoginPacket(pk) => pk.as_ref(),
            V2225::SyncActorPropertyPacket(pk) => pk.as_ref(),
            V2225::SyncWorldClocksPacket(pk) => pk.as_ref(),
            V2225::TakeItemActorPacket(pk) => pk.as_ref(),
            V2225::TextPacket(pk) => pk.as_ref(),
            V2225::TickingAreaLoadStatusPacket(pk) => pk.as_ref(),
            V2225::ToastRequestPacket(pk) => pk.as_ref(),
            V2225::TransferPlayerPacket(pk) => pk.as_ref(),
            V2225::TrimDataPacket(pk) => pk.as_ref(),
            V2225::UnlockedRecipesPacket(pk) => pk.as_ref(),
            V2225::UpdateAbilitiesPacket(pk) => pk.as_ref(),
            V2225::UpdateAdventureSettingsPacket(pk) => pk.as_ref(),
            V2225::UpdateAttributesPacket(pk) => pk.as_ref(),
            V2225::UpdateBlockPacket(pk) => pk.as_ref(),
            V2225::UpdateBlockSyncedPacket(pk) => pk.as_ref(),
            V2225::UpdateClientInputLocksPacket(pk) => pk.as_ref(),
            V2225::UpdateClientOptionsPacket(pk) => pk.as_ref(),
            V2225::UpdateEquipPacket(pk) => pk.as_ref(),
            V2225::UpdatePlayerGameTypePacket(pk) => pk.as_ref(),
            V2225::UpdateSoftEnumPacket(pk) => pk.as_ref(),
            V2225::UpdateSubChunkBlocksPacket(pk) => pk.as_ref(),
            V2225::UpdateTradePacket(pk) => pk.as_ref(),
            V2225::VoxelShapesPacket(pk) => pk.as_ref(),
            V2225::Unknown(pk) => pk.as_ref(),
        }
    }
}
#[cfg(feature = "packet-dyn")]
impl From<V2225> for Box<dyn nexus_protocol_codec::PacketDyn> {
    fn from(val: V2225) -> Box<dyn nexus_protocol_codec::PacketDyn> {
        match val {
            V2225::ActorEventPacket(pk) => pk,
            V2225::ActorPickRequestPacket(pk) => pk,
            V2225::AddActorPacket(pk) => pk,
            V2225::AddBehaviourTreePacket(pk) => pk,
            V2225::AddItemActorPacket(pk) => pk,
            V2225::AddPaintingPacket(pk) => pk,
            V2225::AddPlayerPacket(pk) => pk,
            V2225::AddVolumeEntityPacket(pk) => pk,
            V2225::AgentActionEventPacket(pk) => pk,
            V2225::AgentAnimationPacket(pk) => pk,
            V2225::AnimateEntityPacket(pk) => pk,
            V2225::AnimatePacket(pk) => pk,
            V2225::AnvilDamagePacket(pk) => pk,
            V2225::AutomationClientConnectPacket(pk) => pk,
            V2225::AvailableActorIdentifiersPacket(pk) => pk,
            V2225::AvailableCommandsPacket(pk) => pk,
            V2225::AwardAchievementPacket(pk) => pk,
            V2225::BiomeDefinitionListPacket(pk) => pk,
            V2225::BlockActorDataPacket(pk) => pk,
            V2225::BlockEventPacket(pk) => pk,
            V2225::BlockPickRequestPacket(pk) => pk,
            V2225::BookEditPacket(pk) => pk,
            V2225::BossEventPacket(pk) => pk,
            V2225::CameraAimAssistActorPriorityPacket(pk) => pk,
            V2225::CameraAimAssistInstructionPacket(pk) => pk,
            V2225::CameraAimAssistPacket(pk) => pk,
            V2225::CameraAimAssistPresetsPacket(pk) => pk,
            V2225::CameraInstructionPacket(pk) => pk,
            V2225::CameraPacket(pk) => pk,
            V2225::CameraPresetsPacket(pk) => pk,
            V2225::CameraShakePacket(pk) => pk,
            V2225::CameraSplinePacket(pk) => pk,
            V2225::ChangeDimensionPacket(pk) => pk,
            V2225::ChangeMobPropertyPacket(pk) => pk,
            V2225::ChunkRadiusUpdatedPacket(pk) => pk,
            V2225::ClientBoundAttributeLayerSyncPacket(pk) => pk,
            V2225::ClientBoundCloseFormPacket(pk) => pk,
            V2225::ClientBoundControlSchemeSetPacket(pk) => pk,
            V2225::ClientBoundDataDrivenUICloseScreenPacket(pk) => pk,
            V2225::ClientBoundDataDrivenUIReloadPacket(pk) => pk,
            V2225::ClientBoundDataDrivenUIShowScreenPacket(pk) => pk,
            V2225::ClientBoundDataStorePacket(pk) => pk,
            V2225::ClientBoundDebugRendererPacket(pk) => pk,
            V2225::ClientBoundMapItemDataPacket(pk) => pk,
            V2225::ClientBoundMatchmakingStatePacket(pk) => pk,
            V2225::ClientBoundPlayAudioContentPacket(pk) => pk,
            V2225::ClientBoundStonecutterSetRecipePacket(pk) => pk,
            V2225::ClientBoundTextureShiftPacket(pk) => pk,
            V2225::ClientBoundUpdateSoundDataPacket(pk) => pk,
            V2225::ClientCacheBlobStatusPacket(pk) => pk,
            V2225::ClientCacheMissResponsePacket(pk) => pk,
            V2225::ClientCacheStatusPacket(pk) => pk,
            V2225::ClientToServerHandshakePacket(pk) => pk,
            V2225::CodeBuilderPacket(pk) => pk,
            V2225::CodeBuilderSourcePacket(pk) => pk,
            V2225::CommandBlockUpdatePacket(pk) => pk,
            V2225::CommandOutputPacket(pk) => pk,
            V2225::CommandRequestPacket(pk) => pk,
            V2225::CompletedUsingItemPacket(pk) => pk,
            V2225::ContainerClosePacket(pk) => pk,
            V2225::ContainerOpenPacket(pk) => pk,
            V2225::ContainerRegistryCleanupPacket(pk) => pk,
            V2225::ContainerSetDataPacket(pk) => pk,
            V2225::CorrectPlayerMovePredictionPacket(pk) => pk,
            V2225::CraftingDataPacket(pk) => pk,
            V2225::CreatePhotoPacket(pk) => pk,
            V2225::CreativeContentPacket(pk) => pk,
            V2225::CurrentStructureFeaturePacket(pk) => pk,
            V2225::DeathInfoPacket(pk) => pk,
            V2225::DebugDrawerPacket(pk) => pk,
            V2225::DebugInfoPacket(pk) => pk,
            V2225::DimensionDataPacket(pk) => pk,
            V2225::DisconnectPacket(pk) => pk,
            V2225::EditorNetworkPacket(pk) => pk,
            V2225::EduUriResourcePacket(pk) => pk,
            V2225::EducationSettingsPacket(pk) => pk,
            V2225::EmoteListPacket(pk) => pk,
            V2225::EmotePacket(pk) => pk,
            V2225::FeatureRegistryPacket(pk) => pk,
            V2225::GameRulesChangedPacket(pk) => pk,
            V2225::GameTestRequestPacket(pk) => pk,
            V2225::GameTestResultsPacket(pk) => pk,
            V2225::GraphicsParameterOverridePacket(pk) => pk,
            V2225::GuiDataPickItemPacket(pk) => pk,
            V2225::HurtArmorPacket(pk) => pk,
            V2225::InteractPacket(pk) => pk,
            V2225::InventoryContentPacket(pk) => pk,
            V2225::InventorySlotPacket(pk) => pk,
            V2225::InventoryTransactionPacket(pk) => pk,
            V2225::ItemComponentPacket(pk) => pk,
            V2225::ItemStackRequestPacket(pk) => pk,
            V2225::ItemStackResponsePacket(pk) => pk,
            V2225::JigsawStructureDataPacket(pk) => pk,
            V2225::LabTablePacket(pk) => pk,
            V2225::LecternUpdatePacket(pk) => pk,
            V2225::LegacyTelemetryEventPacket(pk) => pk,
            V2225::LessonProgressPacket(pk) => pk,
            V2225::LevelChunkPacket(pk) => pk,
            V2225::LevelEventGenericPacket(pk) => pk,
            V2225::LevelEventPacket(pk) => pk,
            V2225::LevelSoundEventPacket(pk) => pk,
            V2225::LocatorBarPacket(pk) => pk,
            V2225::LoginPacket(pk) => pk,
            V2225::MapCreateLockedCopyPacket(pk) => pk,
            V2225::MapInfoRequestPacket(pk) => pk,
            V2225::MobArmorEquipmentPacket(pk) => pk,
            V2225::MobEffectPacket(pk) => pk,
            V2225::MobEquipmentPacket(pk) => pk,
            V2225::ModalFormRequestPacket(pk) => pk,
            V2225::ModalFormResponsePacket(pk) => pk,
            V2225::MotionPredictionHintsPacket(pk) => pk,
            V2225::MoveActorAbsolutePacket(pk) => pk,
            V2225::MoveActorDeltaPacket(pk) => pk,
            V2225::MovePlayerPacket(pk) => pk,
            V2225::MovementEffectPacket(pk) => pk,
            V2225::MovementPredictionSyncPacket(pk) => pk,
            V2225::MultiplayerSettingsPacket(pk) => pk,
            V2225::NetworkChunkPublisherUpdatePacket(pk) => pk,
            V2225::NetworkSettingsPacket(pk) => pk,
            V2225::NetworkStackLatencyPacket(pk) => pk,
            V2225::NpcDialoguePacket(pk) => pk,
            V2225::NpcRequestPacket(pk) => pk,
            V2225::OnScreenTextureAnimationPacket(pk) => pk,
            V2225::OpenSignPacket(pk) => pk,
            V2225::PacketViolationWarningPacket(pk) => pk,
            V2225::PartyChangedPacket(pk) => pk,
            V2225::PartyDestinationCookieResponsePacket(pk) => pk,
            V2225::PhotoTransferPacket(pk) => pk,
            V2225::PlaySoundPacket(pk) => pk,
            V2225::PlayStatusPacket(pk) => pk,
            V2225::PlayerActionPacket(pk) => pk,
            V2225::PlayerArmorDamagePacket(pk) => pk,
            V2225::PlayerAuthInputPacket(pk) => pk,
            V2225::PlayerEnchantOptionsPacket(pk) => pk,
            V2225::PlayerFogPacket(pk) => pk,
            V2225::PlayerHotbarPacket(pk) => pk,
            V2225::PlayerListPacket(pk) => pk,
            V2225::PlayerLocationPacket(pk) => pk,
            V2225::PlayerSkinPacket(pk) => pk,
            V2225::PlayerStartItemCooldownPacket(pk) => pk,
            V2225::PlayerToggleCrafterSlotRequestPacket(pk) => pk,
            V2225::PlayerUpdateEntityOverridesPacket(pk) => pk,
            V2225::PlayerVideoCapturePacket(pk) => pk,
            V2225::PositionTrackingDBClientRequestPacket(pk) => pk,
            V2225::PositionTrackingDBServerBroadcastPacket(pk) => pk,
            V2225::PurchaseReceiptPacket(pk) => pk,
            V2225::RecordStartedPacket(pk) => pk,
            V2225::RefreshEntitlementsPacket(pk) => pk,
            V2225::RemoveActorPacket(pk) => pk,
            V2225::RemoveObjectivePacket(pk) => pk,
            V2225::RemoveVolumeEntityPacket(pk) => pk,
            V2225::RequestAbilityPacket(pk) => pk,
            V2225::RequestChunkRadiusPacket(pk) => pk,
            V2225::RequestNetworkSettingsPacket(pk) => pk,
            V2225::RequestPermissionsPacket(pk) => pk,
            V2225::ResourcePackChunkDataPacket(pk) => pk,
            V2225::ResourcePackChunkRequestPacket(pk) => pk,
            V2225::ResourcePackClientResponsePacket(pk) => pk,
            V2225::ResourcePackDataInfoPacket(pk) => pk,
            V2225::ResourcePackStackPacket(pk) => pk,
            V2225::ResourcePacksInfoPacket(pk) => pk,
            V2225::ResourcePacksReadyForValidationPacket(pk) => pk,
            V2225::RespawnPacket(pk) => pk,
            V2225::ScriptMessagePacket(pk) => pk,
            V2225::SendPartyDestinationCookiePacket(pk) => pk,
            V2225::ServerBoundCursorItemDragPacket(pk) => pk,
            V2225::ServerBoundDataDrivenClosedPacket(pk) => pk,
            V2225::ServerBoundDataStorePacket(pk) => pk,
            V2225::ServerBoundDiagnosticsPacket(pk) => pk,
            V2225::ServerBoundLoadingScreenPacket(pk) => pk,
            V2225::ServerBoundMatchmakingCancelPacket(pk) => pk,
            V2225::ServerBoundPackSettingChangePacket(pk) => pk,
            V2225::ServerBoundRegisterAudioContentPacket(pk) => pk,
            V2225::ServerBoundStonecutterSetRecipePacket(pk) => pk,
            V2225::ServerPlayerPostMovePositionPacket(pk) => pk,
            V2225::ServerPresenceInfoPacket(pk) => pk,
            V2225::ServerSettingsRequestPacket(pk) => pk,
            V2225::ServerSettingsResponsePacket(pk) => pk,
            V2225::ServerStatsPacket(pk) => pk,
            V2225::ServerStoreInfoPacket(pk) => pk,
            V2225::ServerToClientHandshakePacket(pk) => pk,
            V2225::SetActorDataPacket(pk) => pk,
            V2225::SetActorLinkPacket(pk) => pk,
            V2225::SetActorMotionPacket(pk) => pk,
            V2225::SetCommandsEnabledPacket(pk) => pk,
            V2225::SetDefaultGameTypePacket(pk) => pk,
            V2225::SetDifficultyPacket(pk) => pk,
            V2225::SetDisplayObjectivePacket(pk) => pk,
            V2225::SetHealthPacket(pk) => pk,
            V2225::SetHudPacket(pk) => pk,
            V2225::SetLastHurtByPacket(pk) => pk,
            V2225::SetLocalPlayerAsInitializedPacket(pk) => pk,
            V2225::SetPassengerOfBlockPacket(pk) => pk,
            V2225::SetPlayerFurnaceOptionsPacket(pk) => pk,
            V2225::SetPlayerGameTypePacket(pk) => pk,
            V2225::SetPlayerInventoryOptionsPacket(pk) => pk,
            V2225::SetScorePacket(pk) => pk,
            V2225::SetScoreboardIdentityPacket(pk) => pk,
            V2225::SetSpawnPositionPacket(pk) => pk,
            V2225::SetTimePacket(pk) => pk,
            V2225::SetTitlePacket(pk) => pk,
            V2225::SettingsCommandPacket(pk) => pk,
            V2225::ShowCreditsPacket(pk) => pk,
            V2225::ShowProfilePacket(pk) => pk,
            V2225::ShowStoreOfferPacket(pk) => pk,
            V2225::SimpleEventPacket(pk) => pk,
            V2225::SimulationTypePacket(pk) => pk,
            V2225::SpawnExperienceOrbPacket(pk) => pk,
            V2225::SpawnParticleEffectPacket(pk) => pk,
            V2225::StartGamePacket(pk) => pk,
            V2225::StopSoundPacket(pk) => pk,
            V2225::StructureBlockUpdatePacket(pk) => pk,
            V2225::StructureDataRequestPacket(pk) => pk,
            V2225::StructureDataResponsePacket(pk) => pk,
            V2225::SubChunkPacket(pk) => pk,
            V2225::SubChunkRequestPacket(pk) => pk,
            V2225::SubClientLoginPacket(pk) => pk,
            V2225::SyncActorPropertyPacket(pk) => pk,
            V2225::SyncWorldClocksPacket(pk) => pk,
            V2225::TakeItemActorPacket(pk) => pk,
            V2225::TextPacket(pk) => pk,
            V2225::TickingAreaLoadStatusPacket(pk) => pk,
            V2225::ToastRequestPacket(pk) => pk,
            V2225::TransferPlayerPacket(pk) => pk,
            V2225::TrimDataPacket(pk) => pk,
            V2225::UnlockedRecipesPacket(pk) => pk,
            V2225::UpdateAbilitiesPacket(pk) => pk,
            V2225::UpdateAdventureSettingsPacket(pk) => pk,
            V2225::UpdateAttributesPacket(pk) => pk,
            V2225::UpdateBlockPacket(pk) => pk,
            V2225::UpdateBlockSyncedPacket(pk) => pk,
            V2225::UpdateClientInputLocksPacket(pk) => pk,
            V2225::UpdateClientOptionsPacket(pk) => pk,
            V2225::UpdateEquipPacket(pk) => pk,
            V2225::UpdatePlayerGameTypePacket(pk) => pk,
            V2225::UpdateSoftEnumPacket(pk) => pk,
            V2225::UpdateSubChunkBlocksPacket(pk) => pk,
            V2225::UpdateTradePacket(pk) => pk,
            V2225::VoxelShapesPacket(pk) => pk,
            V2225::Unknown(pk) => pk,
        }
    }
}
