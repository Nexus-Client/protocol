pub trait ProtoVersionPackets {
    type ActorEventPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ActorPickRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AddActorPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AddBehaviourTreePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AddItemActorPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AddPaintingPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AddPlayerPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AddVolumeEntityPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AgentActionEventPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AgentAnimationPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AnimateEntityPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AnimatePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AnvilDamagePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AutomationClientConnectPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AvailableActorIdentifiersPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AvailableCommandsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AwardAchievementPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeDefinitionListPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BlockActorDataPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BlockEventPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BlockPickRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BookEditPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BossEventPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraAimAssistActorPriorityPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraAimAssistInstructionPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraAimAssistPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraAimAssistPresetsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraInstructionPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraPresetsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraShakePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraSplinePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ChangeDimensionPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ChangeMobPropertyPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ChatPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ChunkRadiusUpdatedPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundAttributeLayerSyncPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundCloseFormPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundControlSchemeSetPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundDataDrivenUICloseAllScreensPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundDataDrivenUICloseScreenPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundDataDrivenUIReloadPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundDataDrivenUIShowScreenPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundDataStorePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundDebugRendererPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundMapItemDataPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundMatchmakingStatePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundMusicPlaybackFailurePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundOnlineMusicPlaybackResponsePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundPlayAudioContentPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundStonecutterSetRecipePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundTextureShiftPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientBoundUpdateSoundDataPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientCacheBlobStatusPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientCacheMissResponsePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientCacheStatusPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ClientToServerHandshakePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CodeBuilderPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CodeBuilderSourcePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CommandBlockUpdatePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CommandOutputPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CommandRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CompletedUsingItemPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CompressedBiomeDefinitionListPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ContainerClosePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ContainerOpenPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ContainerRegistryCleanupPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ContainerSetDataPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CorrectPlayerMovePredictionPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CraftingDataPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CreatePhotoPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CreativeContentPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CurrentStructureFeaturePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type DeathInfoPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type DebugDrawerPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type DebugInfoPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type DimensionDataPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type DisconnectPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type EditorNetworkPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type EduUriResourcePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type EducationSettingsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type EmoteListPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type EmotePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type FeatureRegistryPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type FilterTextPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type GameRulesChangedPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type GameTestRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type GameTestResultsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type GraphicsParameterOverridePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type GuiDataPickItemPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type HurtArmorPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InteractPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InventoryContentPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InventorySlotPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InventoryTransactionPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemComponentPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemStackRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemStackResponsePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type JigsawStructureDataPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LabTablePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LecternUpdatePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LegacyTelemetryEventPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LessonProgressPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LevelChunkPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LevelEventGenericPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LevelEventPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LevelSoundEventPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LevelSoundEventV1Packet: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LevelSoundEventV2Packet: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LocatorBarPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LoginPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MapCreateLockedCopyPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MapInfoRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MobArmorEquipmentPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MobEffectPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MobEquipmentPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ModalFormRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ModalFormResponsePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MotionPredictionHintsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MoveActorAbsolutePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MoveActorDeltaPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MovePlayerPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MovementEffectPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MovementPredictionSyncPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MultiplayerSettingsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type NetworkChunkPublisherUpdatePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type NetworkSettingsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type NetworkStackLatencyPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type NpcDialoguePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type NpcRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type OnScreenTextureAnimationPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type OpenSignPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PacketViolationWarningPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PartyChangedPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PartyDestinationCookieResponsePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PassengerJumpPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PhotoTransferPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlaySoundPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayStatusPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerActionPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerArmorDamagePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerAuthInputPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerEnchantOptionsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerFogPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerHotbarPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerInputPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerListPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerLocationPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerSkinPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerStartItemCooldownPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerToggleArmorVisibilityRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerToggleCrafterSlotRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerUpdateEntityOverridesPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerVideoCapturePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PositionTrackingDBClientRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PositionTrackingDBServerBroadcastPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PurchaseReceiptPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RecordStartedPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RefreshEntitlementsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RemoveActorPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RemoveObjectivePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RemoveVolumeEntityPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RequestAbilityPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RequestChunkRadiusPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RequestNetworkSettingsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RequestPermissionsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ResourcePackChunkDataPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ResourcePackChunkRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ResourcePackClientResponsePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ResourcePackDataInfoPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ResourcePackStackPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ResourcePacksInfoPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ResourcePacksReadyForValidationPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RespawnPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ScriptMessagePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SendPartyDestinationCookiePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerBoundCursorItemDragPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerBoundDataDrivenClosedPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerBoundDataStorePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerBoundDiagnosticsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerBoundLoadingScreenPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerBoundMatchmakingCancelPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerBoundPackSettingChangePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerBoundRegisterAudioContentPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerBoundRequestOnlineMusicPlaybackPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerBoundStonecutterSetRecipePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerPlayerPostMovePositionPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerPresenceInfoPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerSettingsRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerSettingsResponsePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerStatsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerStoreInfoPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerToClientHandshakePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetActorDataPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetActorLinkPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetActorMotionPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetCommandsEnabledPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetDefaultGameTypePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetDifficultyPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetDisplayObjectivePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetHealthPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetHudPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetLastHurtByPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetLocalPlayerAsInitializedPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetMovementAuthorityPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetPassengerOfBlockPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetPlayerFurnaceOptionsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetPlayerGameTypePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetPlayerInventoryOptionsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetScorePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetScoreboardIdentityPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetSpawnPositionPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetTimePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SetTitlePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SettingsCommandPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ShowCreditsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ShowProfilePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ShowStoreOfferPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SimpleEventPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SimulationTypePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SpawnExperienceOrbPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SpawnParticleEffectPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type StartGamePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type StopSoundPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type StructureBlockUpdatePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type StructureDataRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type StructureDataResponsePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SubChunkPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SubChunkRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SubClientLoginPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SyncActorPropertyPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SyncWorldClocksPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type TakeItemActorPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type TextPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type TickSyncPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type TickingAreaLoadStatusPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ToastRequestPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type TransferPlayerPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type TrimDataPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UnlockedRecipesPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UpdateAbilitiesPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UpdateAdventureSettingsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UpdateAttributesPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UpdateBlockPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UpdateBlockSyncedPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UpdateClientInputLocksPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UpdateClientOptionsPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UpdateEquipPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UpdatePlayerGameTypePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UpdateSoftEnumPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UpdateSubChunkBlocksPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UpdateTradePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type VirtualContainerClosePacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type VirtualContainerOpenPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type VoxelShapesPacket: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
}
pub trait ProtoVersionTypes {
    type ActorLink: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ActorRuntimeID: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ActorUniqueID: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AdventureSettings: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BaseDescription: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BaseGameVersion: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeCappedSurfaceData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeClimateData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeConditionalTransformationData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeConsolidatedFeatureList: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeCoordinateData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeDefinition: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeDefinitionChunkGenData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeElementData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeLegacyWorldGenRulesData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeMesaSurfaceData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeMountainParamsData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeMultinoiseGenRulesData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeNoiseGradientSurfaceData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeOverworldGenRulesData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeReplacementData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeScatterParamData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeSurfaceBuilderData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeSurfaceMaterialAdjustmentData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeSurfaceMaterialData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeWeightedData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BiomeWeightedTemperatureData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BlockPos: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraAimAssistCategories: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraAimAssistCategory: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraAimAssistItemSettings: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraAimAssistPreset: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraAimAssistPresetDefinition: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraAimAssistPriority: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraPreset: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraPresets: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraSplineInstruction: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ChunkPos: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type Color: nexus_protocol_codec::ProtoCodec + Clone + std::fmt::Debug + Send + Sync + 'static;
    type CommandOriginData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ContainerMixDataEntry: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CraftingDataEntry: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CraftingRecipeIngredient: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type DataItem: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type DebugShape: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type DimensionDefinitionGroup: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type EduSharedUriResource: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type EducationLevelSettings: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type EntityNetID: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type Experiments: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type FullContainerName: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type GameRulesChangedPacketData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type GatheringsConfig: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InventoryAction: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InventorySource: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InventoryTransaction: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemEnchants: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemReleaseTransactionData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemStackRequestNetworkItemInstanceDescriptor: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemStackRequestSlotInfo: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemStackResponseContainerInfo: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemStackResponseInfo: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemStackResponseSlotInfo: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemUseOnEntityTransactionData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemUseTransactionData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LevelSettings: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MapDecoration: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MapItemTrackedActorUniqueID: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MaterialReducerDataEntry: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MolangVariableMap: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MoveActorAbsoluteData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MoveActorDeltaData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MovePlayerTeleportData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MultiRecipe: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type NetworkBlockPosition: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type NetworkItemInstanceDescriptor: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type NetworkItemStackDescriptor: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type NetworkItemStackDescriptorV2: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type NetworkPermissions: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PackedItemUseLegacyInventoryTransaction: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PassengerOfBlockArguments: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerBlockActionData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PositionTrackingId: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PotionMixDataEntry: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PropertySyncData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RecipeIngredient: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RecipeUnlockingRequirement: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type RedactableString: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ScoreboardId: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SerializedAbilitiesData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SerializedSkin: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ShapedRecipe: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ShapelessRecipe: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ShulkerBoxRecipe: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SignedAudioContent: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SmithingTransformRecipe: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SmithingTrimRecipe: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SoundData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SpawnSettings: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type StructureEditorData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type StructureSettings: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SubChunkPos: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SubChunkPosOffset: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SyncedPlayerMovementSettings: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type WebSocketPacketData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
}
pub trait ProtoVersionEnums {
    type AbilitiesIndex: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ActorBlockSyncMessageID: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ActorDamageCause: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ActorDataIDs: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ActorEvent: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ActorFlags: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ActorLinkType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ActorType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AgentActionType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AimAssistAction: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AnimatedTextureType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AnimationExpression: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AnimationMode: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ArmSizeType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AttributeModifierOperation: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AttributeOperands: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type AuthoritativeMovementMode: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BookEditAction: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BossEventUpdateType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type BuildPlatform: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraAimAssistOperation: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraShakeAction: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraShakeType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraSplineEaseType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CameraSplineType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ChatRestrictionLevel: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CodeBuilderCodeStatus: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CodeBuilderStorageCategory: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CodeBuilderStorageOperation: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CommandBlockMode: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CommandOriginType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CommandOutputType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CommandParameterOption: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CommandPermissionLevel: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ComplexInventoryTransactionType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ConnectionFailReason: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ContainerEnumName: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ContainerID: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ContainerType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ControlScheme: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type CraftingDataEntryType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type DataItemType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type Difficulty: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type EasingType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type EditorWorldType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type EducationEditionOffer: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type EnchantType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type GamePublishSetting: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type GameType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type GeneratorType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type HudElement: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type HudVisibility: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type IdentityDefinitionType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InputMode: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InteractionType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InventoryLayout: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InventoryLeftTabIndex: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InventoryRightTabIndex: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InventorySourceFlags: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type InventorySourceType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemDescriptorType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemReleaseInventoryTransactionType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemStackNetResult: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemStackRequestActionType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemUseInventoryTransactionType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemUseMethod: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemUseOnActorInventoryTransactionType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ItemVersion: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LabTableReactionType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LessonAction: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LevelEvent: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type LevelSoundEventType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MinecraftPacketIds: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type Mirror: nexus_protocol_codec::ProtoCodec + Clone + std::fmt::Debug + Send + Sync + 'static;
    type ModalFormCancelReason: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MolangVersion: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MovementEffectType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type MultiplayerSettingsPacketType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type NewInteractionModel: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ObjectiveSortOrder: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type POIBlockInteractionType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PackType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PacketCompressionAlgorithm: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PacketViolationSeverity: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PacketViolationType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ParticleType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PersonaPieceType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PhotoType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayStatus: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerAuthInputData: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerPermissionLevel: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerPositionMode: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PlayerRespawnState: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type PredictionType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ResourcePackResponse: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type Rotation: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ServerAuthMovementMode: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type ShowStoreOfferRedirectType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SimulationType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SoftEnumUpdateType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SpawnBiomeType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type SpawnPositionType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type StructureBlockType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type StructureRedstoneSaveMode: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type StructureTemplateRequestOperation: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type StructureTemplateResponseType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type TeleportationCause: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type TextPacketType: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type TextProcessingEventOrigin: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
    type UIProfile: nexus_protocol_codec::ProtoCodec
        + Clone
        + std::fmt::Debug
        + Send
        + Sync
        + 'static;
}
pub trait ProtoVersion:
    ProtoVersionPackets
    + ProtoVersionTypes
    + ProtoVersionEnums
    + std::fmt::Debug
    + Send
    + Sync
    + 'static
{
    const PROTOCOL_VERSION: u32;
    const PROTOCOL_BRANCH: &str;
    const GAME_VERSION: &str;
    const RAKNET_VERSION: u8;
}
