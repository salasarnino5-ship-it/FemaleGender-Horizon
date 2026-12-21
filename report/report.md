# Horizon port report: Female Gender Mod

`female_gender_mod` 5.1.1 · Female-Gender-Mod-5.1.1+mc26.3-fabric.jar · 225 classes

**Partly convertible**

| Status | Count | Meaning |
|---|---|---|
| auto | 7 | The Horizon hook or injection is known: the wiring can be generated. The Java body still has to become Rust. |
| content | 2 | Data and assets: horizon-port-pack carries these into a content mod (.hmod). |
| needs-mapping | 10 | The kind of change carries over, but the matching Horizon function isn't in the table yet. Run `match`. |
| needs-translation | 11 | No direct equivalent: a person (or an AI agent) has to rewrite this part. |
| unsupported | 11 | Horizon has nothing this can attach to yet. |

## Entry points

- `main`: com.wildfire.fabric.common.WildfireGenderFabric
- `client`: com.wildfire.fabric.client.WildfireGenderClientFabric
- `modmenu`: com.wildfire.fabric.client.compat.ModMenuIntegration
- `fabric-datagen`: com.wildfire.fabric.datagen.WildfireGenderDataGenerator

## Fabric events

| Event | In | Horizon | Status | Note |
|---|---|---|---|---|
| ClientCommandRegistrationCallback.EVENT | `WildfireGenderClientFabric` | hook `command` | auto | The Fabric API layer's command engine runs the Brigadier tree: literals, integer/long/float/double/bool/string arguments with bounds, executes; requires and suggests are left out. |
| KeyMappingHelper.registerKeyMapping | `WildfireGenderClientFabric` | hook `key` | auto | Mojang-named variant of KeyBindingHelper. |
| ClientTickEvents.END_CLIENT_TICK | `WildfireGenderClientFabric` | hook `tick` | auto | The Fabric API layer (jfabricapi.rs) runs START_CLIENT_TICK, then the level ticks (START/END_LEVEL_TICK, while in a world), then END_CLIENT_TICK, from Horizon's tick hook, in the window's Game only. |
| ClientPlayConnectionEvents.DISCONNECT | `WildfireGenderClientFabric` | hook `tick` | auto | The Fabric API layer runs JOIN on the window's first tick with a player after none, DISCONNECT on the first tick without one after. |
| ClientPlayConnectionEvents.JOIN | `WildfireGenderClientFabric` | hook `tick` | auto | The Fabric API layer runs JOIN on the window's first tick with a player after none, DISCONNECT on the first tick without one after. |
| HudElementRegistry.attachElementAfter | `WildfireGenderClientFabric` | hook `hud` | auto |  |
| CommandRegistrationCallback.EVENT | `WildfireGenderFabric` | hook `command` | needs-translation | Server commands. Horizon's command hook is client-side. |
| ServerPlayNetworking.canSend | `FabricNetworking` | – | unsupported | Custom packets aren't supported. |
| ClientPlayNetworking.canSend | `FabricNetworking` | – | unsupported | Custom packets aren't supported. |
| ServerPlayNetworking.send | `FabricNetworking` | – | unsupported | Custom packets aren't supported. |
| ClientPlayNetworking.send | `FabricNetworking` | – | unsupported | Custom packets aren't supported. |
| ClientPlayConnectionEvents.INIT | `FabricSync` | hook `tick` | auto | The Fabric API layer runs JOIN on the window's first tick with a player after none, DISCONNECT on the first tick without one after. |
| PayloadTypeRegistry.serverboundPlay | `FabricSync` | – | unsupported | Horizon speaks the vanilla protocol; custom packets aren't supported. |
| PayloadTypeRegistry.register | `FabricSync` | – | unsupported | Horizon speaks the vanilla protocol; custom packets aren't supported. |
| PayloadTypeRegistry.clientboundPlay | `FabricSync` | – | unsupported | Horizon speaks the vanilla protocol; custom packets aren't supported. |
| PayloadTypeRegistry.serverboundConfiguration | `FabricSync` | – | unsupported | Horizon speaks the vanilla protocol; custom packets aren't supported. |
| PayloadTypeRegistry.clientboundConfiguration | `FabricSync` | – | unsupported | Horizon speaks the vanilla protocol; custom packets aren't supported. |
| ClientPlayNetworking.registerReceiver | `FabricSync` | – | unsupported | Custom packets aren't supported. |
| ServerPlayNetworking.registerReceiver | `FabricSync` | – | unsupported | Custom packets aren't supported. |

## Mixins

| Injection | In | Horizon | Status | Note |
|---|---|---|---|---|
| @Inject(INVOKE) on LivingEntity.handleDamageEvent at Lnet/minecraft/world/entity/LivingEntity;playSound(Lnet/minecraft/sounds/SoundEvent;FF)V | `LivingEntityMixin.playGenderHurtSound` | BEFORE_CALL | needs-mapping | Only whole statements, plain let initializers and block tails can be selected. No Horizon function known for LivingEntity.handleDamageEvent: run `match`. The call it hooks (LivingEntity.playSound) isn't mapped to a Rust function yet. |
| @ModifyArg(INVOKE) on ArmorStand.swapItem at Lnet/minecraft/world/entity/decoration/ArmorStand;setItemSlot(Lnet/minecraft/world/entity/EquipmentSlot;Lnet/minecraft/world/item/ItemStack;)V | `ArmorStandMixin.attachBreastData` | MODIFY_ARG | needs-mapping | No Horizon function known for ArmorStand.swapItem: run `match`. The call it hooks (ArmorStand.setItemSlot) isn't mapped to a Rust function yet. |
| @ModifyArg(INVOKE) on ArmorStand.swapItem at Lnet/minecraft/world/entity/player/Player;setItemInHand(Lnet/minecraft/world/InteractionHand;Lnet/minecraft/world/item/ItemStack;)V | `ArmorStandMixin.removeBreastDataOnReplace` | MODIFY_ARG | needs-mapping | No Horizon function known for ArmorStand.swapItem: run `match`. The call it hooks (Player.setItemInHand) isn't mapped to a Rust function yet. |
| @ModifyArg(INVOKE) on ArmorStand.brokenByAnything at Lnet/minecraft/world/level/block/Block;popResource(Lnet/minecraft/world/level/Level;Lnet/minecraft/core/BlockPos;Lnet/minecraft/world/item/ItemStack;)V | `ArmorStandMixin.removeBreastDataOnBreak` | MODIFY_ARG | needs-mapping | No Horizon function known for ArmorStand.brokenByAnything: run `match`. The call it hooks (Block.popResource) isn't mapped to a Rust function yet. |
| @ModifyReturnValue(RETURN) on AvatarRenderer.shouldShowName | `AvatarRendererMixin.forceLabel` | RETURN | needs-mapping | No Horizon function known for AvatarRenderer.shouldShowName: run `match`. |
| @Inject(INVOKE) on AvatarRenderer.submitNameDisplay at Lcom/mojang/blaze3d/vertex/PoseStack;pushPose()V | `AvatarRendererMixin.renderNametag` | AFTER_CALL | needs-mapping | No Horizon function known for AvatarRenderer.submitNameDisplay: run `match`. The call it hooks (PoseStack.pushPose) isn't mapped to a Rust function yet. |
| @Inject(TAIL) on EntityRenderer.createRenderState | `EntityRendererMixin.captureEntityRenderState` | RETURN | needs-mapping | Horizon has no TAIL: RETURN runs at every exit, early ones too. No Horizon function known for EntityRenderer.createRenderState: run `match`. |
| @WrapOperation(INVOKE) on ItemStack.addAttributeTooltips at Lnet/minecraft/world/item/ItemStack;forEachModifier(Lnet/minecraft/world/entity/EquipmentSlotGroup;Lorg/apache/commons/lang3/function/TriConsumer;)V | `ItemStackMixin.appendPhysicsStats` | WRAP_OPERATION | needs-mapping | No Horizon function known for ItemStack.addAttributeTooltips: run `match`. The call it hooks (ItemStack.forEachModifier) isn't mapped to a Rust function yet. |
| @Inject(TAIL) on LivingEntity.tick | `LivingEntityMixin.onTick` | RETURN | needs-mapping | Horizon has no TAIL: RETURN runs at every exit, early ones too. No Horizon function known for LivingEntity.tick: run `match`. |
| @Accessor on MinecraftServicesSessionService.discoveryService | `SessionServiceAccessor.getDiscoveryService` | GET | needs-mapping | A [[bridge]] GET (SET for a setter) on the Rust struct's field. No Horizon function known for MinecraftServicesSessionService.discoveryService: run `match`. |

## Classes extending the game

| Class | In | Status | Note |
|---|---|---|---|
| extends ClientMannequin | `FakeGUIPlayer$GUIMannequin` | needs-translation | No mapping for this superclass yet. |
| extends Button | `WildfireButton` | needs-translation | No mapping for this superclass yet. |
| extends AbstractWidget | `WildfireSlider` | needs-translation | No mapping for this superclass yet. |
| extends Screen | `BaseWildfireScreen` | needs-translation | No general screen hook; simple option pages can use the settings hook. |
| extends Model | `BreastModel` | needs-translation | No mapping for this superclass yet. |
| extends RenderLayer | `GenderLayer` | needs-translation | No mapping for this superclass yet. |
| extends SimpleJsonResourceReloadListener | `GenderArmorResourceManager` | needs-translation | No mapping for this superclass yet. |
| extends StringRepresentableArgument | `SyncVerbosity$SyncVerbosityArgumentType` | needs-translation | No mapping for this superclass yet. |
| extends ConfirmScreen | `ModMenuIntegration$NotInWorldScreen` | needs-translation | No mapping for this superclass yet. |

## Access wideners

| File | In | Status | Note |
|---|---|---|---|
| access widener (opens private game fields) | `female_gender_mod.classtweaker` | needs-translation | Native helpers already see the game's fields, once each field is mapped. |

## Content

| What | In | Status | Note |
|---|---|---|---|
| registers blocks or items in code | `FabricClientHelper` | content | Registration and properties: horizon-port-pack carries them as a content mod. |
| 69 asset files, 0 data files | `jar resources` | content | Recipes, loot, tags, models, textures, worldgen: horizon-port-pack carries these. |

## Game methods and fields used

8 of 451 are mapped to Horizon. Every Java body that uses an unmapped one needs it mapped before its Rust can be written.

<details><summary>Mapped</summary>

| Java | Horizon |
|---|---|
| `net/minecraft/client/KeyMapping#<init>` | `self.native_mod_key(MOD_ID, name, default)` |
| `net/minecraft/client/KeyMapping#consumeClick` | `key == self.native_mod_key(..) && pressed, in the key hook` |
| `net/minecraft/client/KeyMapping#isDown` | `self.native_mapping(name) for vanilla keys; track key hook presses for the mod's own` |
| `net/minecraft/client/Minecraft#font` | `(implicit)` |
| `net/minecraft/client/Minecraft#getInstance` | `self` |
| `net/minecraft/client/Minecraft#player` | `self.native_player()` |
| `net/minecraft/client/gui/Font#width` | `self.native_text_width(text)` |
| `net/minecraft/core/Registry#registerForHolder` | content |

</details>

<details><summary>Not mapped yet</summary>

| Java | Kind | Classes using it |
|---|---|---|
| `com/mojang/authlib/services/MinecraftServicesSessionService#discoveryService` | method | 1 |
| `com/mojang/blaze3d/platform/InputConstants#UNKNOWN` | field | 1 |
| `com/mojang/blaze3d/platform/InputConstants$Key#getValue` | method | 1 |
| `com/mojang/blaze3d/platform/Window#getScreenWidth` | method | 1 |
| `com/mojang/blaze3d/platform/cursor/CursorTypes#NOT_ALLOWED` | field | 2 |
| `com/mojang/blaze3d/platform/cursor/CursorTypes#POINTING_HAND` | field | 2 |
| `com/mojang/blaze3d/platform/cursor/CursorTypes#RESIZE_EW` | field | 1 |
| `com/mojang/blaze3d/vertex/PoseStack#last` | method | 2 |
| `com/mojang/blaze3d/vertex/PoseStack#popPose` | method | 2 |
| `com/mojang/blaze3d/vertex/PoseStack#pushPose` | method | 3 |
| `com/mojang/blaze3d/vertex/PoseStack#rotateDegrees` | method | 1 |
| `com/mojang/blaze3d/vertex/PoseStack#scale` | method | 3 |
| `com/mojang/blaze3d/vertex/PoseStack#translate` | method | 3 |
| `com/mojang/blaze3d/vertex/PoseStack$Pose#normal` | method | 1 |
| `com/mojang/blaze3d/vertex/PoseStack$Pose#pose` | method | 1 |
| `com/mojang/blaze3d/vertex/PoseStack$Pose#rotate` | method | 1 |
| `com/mojang/blaze3d/vertex/VertexConsumer#addVertex` | method | 1 |
| `net/minecraft/ChatFormatting#BLUE` | field | 1 |
| `net/minecraft/ChatFormatting#GRAY` | field | 1 |
| `net/minecraft/ChatFormatting#GREEN` | field | 1 |
| `net/minecraft/ChatFormatting#LIGHT_PURPLE` | field | 2 |
| `net/minecraft/ChatFormatting#RESET` | field | 1 |
| `net/minecraft/ChatFormatting#UNDERLINE` | field | 1 |
| `net/minecraft/ChatFormatting#WHITE` | field | 1 |
| `net/minecraft/Optionull#map` | method | 2 |
| `net/minecraft/Optionull#mapOrDefault` | method | 1 |
| `net/minecraft/TracingExecutor#forName` | method | 2 |
| `net/minecraft/client/KeyMapping#getTranslatedKeyMessage` | method | 2 |
| `net/minecraft/client/KeyMapping$Category#register` | method | 1 |
| `net/minecraft/client/Minecraft#crosshairPickEntity` | field | 2 |
| `net/minecraft/client/Minecraft#execute` | method | 2 |
| `net/minecraft/client/Minecraft#getConnection` | method | 3 |
| `net/minecraft/client/Minecraft#getEntityRenderDispatcher` | method | 1 |
| `net/minecraft/client/Minecraft#getSoundManager` | method | 1 |
| `net/minecraft/client/Minecraft#getUser` | method | 1 |
| `net/minecraft/client/Minecraft#getWindow` | method | 1 |
| `net/minecraft/client/Minecraft#gui` | field | 11 |
| `net/minecraft/client/Minecraft#hasControlDown` | method | 1 |
| `net/minecraft/client/Minecraft#hasShiftDown` | method | 1 |
| `net/minecraft/client/Minecraft#isLocalServer` | method | 1 |
| `net/minecraft/client/Minecraft#level` | field | 6 |
| `net/minecraft/client/Minecraft#options` | field | 1 |
| `net/minecraft/client/Minecraft#playerSkinRenderCache` | method | 1 |
| `net/minecraft/client/Minecraft#schedule` | method | 1 |
| `net/minecraft/client/Minecraft#services` | method | 2 |
| `net/minecraft/client/Options#keyPlayerList` | field | 1 |
| `net/minecraft/client/User#getAccessToken` | method | 1 |
| `net/minecraft/client/User#getName` | method | 1 |
| `net/minecraft/client/User#getProfileId` | method | 1 |
| `net/minecraft/client/entity/ClientAvatarEntity#getSkin` | method | 1 |
| `net/minecraft/client/entity/ClientMannequin#<init>` | method | 1 |
| `net/minecraft/client/entity/ClientMannequin#setSkin` | method | 1 |
| `net/minecraft/client/gui/Font#isBidirectional` | method | 2 |
| `net/minecraft/client/gui/Font#split` | method | 3 |
| `net/minecraft/client/gui/Gui#hud` | field | 2 |
| `net/minecraft/client/gui/Gui#screen` | method | 3 |
| `net/minecraft/client/gui/Gui#setScreen` | method | 6 |
| `net/minecraft/client/gui/Gui#toastManager` | method | 1 |
| `net/minecraft/client/gui/GuiGraphicsExtractor#blit` | method | 5 |
| `net/minecraft/client/gui/GuiGraphicsExtractor#blitSprite` | method | 5 |
| `net/minecraft/client/gui/GuiGraphicsExtractor#disableScissor` | method | 1 |
| `net/minecraft/client/gui/GuiGraphicsExtractor#enableScissor` | method | 1 |
| `net/minecraft/client/gui/GuiGraphicsExtractor#fill` | method | 4 |
| `net/minecraft/client/gui/GuiGraphicsExtractor#guiWidth` | method | 4 |
| `net/minecraft/client/gui/GuiGraphicsExtractor#pose` | method | 1 |
| `net/minecraft/client/gui/GuiGraphicsExtractor#requestCursor` | method | 2 |
| `net/minecraft/client/gui/GuiGraphicsExtractor#setComponentTooltipForNextFrame` | method | 1 |
| `net/minecraft/client/gui/GuiGraphicsExtractor#setTooltipForNextFrame` | method | 1 |
| `net/minecraft/client/gui/GuiGraphicsExtractor#text` | method | 2 |
| `net/minecraft/client/gui/Hud#getTabList` | method | 2 |
| `net/minecraft/client/gui/components/AbstractWidget#<init>` | method | 1 |
| `net/minecraft/client/gui/components/AbstractWidget#active` | field | 2 |
| `net/minecraft/client/gui/components/AbstractWidget#keyPressed` | method | 1 |
| `net/minecraft/client/gui/components/AbstractWidget#keyReleased` | method | 1 |
| `net/minecraft/client/gui/components/Button#<init>` | method | 1 |
| `net/minecraft/client/gui/components/Button#active` | field | 1 |
| `net/minecraft/client/gui/components/Button#builder` | method | 1 |
| `net/minecraft/client/gui/components/Button#setMessage` | method | 1 |
| `net/minecraft/client/gui/components/Button$Builder#build` | method | 1 |
| `net/minecraft/client/gui/components/PlayerTabOverlay#footer` | field | 1 |
| `net/minecraft/client/gui/components/PlayerTabOverlay#getNameForDisplay` | method | 1 |
| `net/minecraft/client/gui/components/PlayerTabOverlay#getPlayerInfos` | method | 1 |
| `net/minecraft/client/gui/components/PlayerTabOverlay#header` | field | 1 |
| `net/minecraft/client/gui/components/PlayerTabOverlay#visible` | field | 2 |
| `net/minecraft/client/gui/components/Tooltip#create` | method | 5 |
| `net/minecraft/client/gui/components/WidgetTooltipHolder#<init>` | method | 1 |
| `net/minecraft/client/gui/components/WidgetTooltipHolder#refreshTooltipForNextRenderPass` | method | 1 |
| `net/minecraft/client/gui/components/WidgetTooltipHolder#set` | method | 1 |
| `net/minecraft/client/gui/components/debug/DebugScreenDisplayer#addToGroup` | method | 3 |
| `net/minecraft/client/gui/components/debug/DebugScreenEntries#register` | method | 1 |
| `net/minecraft/client/gui/components/toasts/Toast$Visibility#HIDE` | field | 1 |
| `net/minecraft/client/gui/components/toasts/Toast$Visibility#SHOW` | field | 1 |
| `net/minecraft/client/gui/components/toasts/ToastManager#addToast` | method | 1 |
| `net/minecraft/client/gui/layouts/LinearLayout#addChild` | method | 1 |
| `net/minecraft/client/gui/narration/NarratedElementType#TITLE` | field | 1 |
| `net/minecraft/client/gui/narration/NarratedElementType#USAGE` | field | 1 |
| `net/minecraft/client/gui/narration/NarrationElementOutput#add` | method | 1 |
| `net/minecraft/client/gui/navigation/ScreenRectangle#empty` | method | 1 |
| `net/minecraft/client/gui/screens/ConfirmScreen#<init>` | method | 1 |
| `net/minecraft/client/gui/screens/Screen#<init>` | method | 1 |
| `net/minecraft/client/gui/screens/Screen#init` | method | 1 |
| `net/minecraft/client/gui/screens/inventory/InventoryScreen#extractEntityInInventoryFollowsMouse` | method | 4 |
| `net/minecraft/client/gui/screens/inventory/InventoryScreen#extractRenderState` | method | 1 |
| `net/minecraft/client/input/KeyEvent#key` | method | 1 |
| `net/minecraft/client/input/MouseButtonEvent#button` | method | 1 |
| `net/minecraft/client/input/MouseButtonEvent#x` | method | 2 |
| `net/minecraft/client/input/MouseButtonEvent#y` | method | 1 |
| `net/minecraft/client/model/HumanoidModel#body` | field | 1 |
| `net/minecraft/client/model/HumanoidModel#createMesh` | method | 1 |
| `net/minecraft/client/model/HumanoidModel#root` | method | 1 |
| `net/minecraft/client/model/Model#<init>` | method | 1 |
| `net/minecraft/client/model/geom/ModelPart#translateAndRotate` | method | 1 |
| `net/minecraft/client/model/geom/builders/CubeDeformation#NONE` | field | 1 |
| `net/minecraft/client/model/geom/builders/MeshDefinition#getRoot` | method | 1 |
| `net/minecraft/client/model/geom/builders/PartDefinition#bake` | method | 1 |
| `net/minecraft/client/model/geom/builders/PartDefinition#clearRecursively` | method | 1 |
| `net/minecraft/client/multiplayer/ClientLevel#getScoreboard` | method | 1 |
| `net/minecraft/client/multiplayer/ClientPacketListener#getConnection` | method | 3 |
| `net/minecraft/client/multiplayer/ClientPacketListener#getListedOnlinePlayers` | method | 1 |
| `net/minecraft/client/multiplayer/ClientPacketListener#getOnlinePlayers` | method | 1 |
| `net/minecraft/client/multiplayer/ClientPacketListener#onlineMode` | method | 2 |
| `net/minecraft/client/multiplayer/PlayerInfo#getProfile` | method | 2 |
| `net/minecraft/client/multiplayer/PlayerInfo#getTeam` | method | 1 |
| `net/minecraft/client/player/LocalPlayer#autoJumpTime` | field | 1 |
| `net/minecraft/client/player/LocalPlayer#connection` | field | 3 |
| `net/minecraft/client/player/LocalPlayer#getUUID` | method | 8 |
| `net/minecraft/client/renderer/OrderedSubmitNodeCollector#submitModel` | method | 1 |
| `net/minecraft/client/renderer/RenderPipelines#GUI_TEXTURED` | field | 1 |
| `net/minecraft/client/renderer/SubmitNodeCollector#order` | method | 1 |
| `net/minecraft/client/renderer/SubmitNodeCollector#submitModel` | method | 1 |
| `net/minecraft/client/renderer/SubmitNodeCollector#submitNameTag` | method | 1 |
| `net/minecraft/client/renderer/entity/EntityRenderDispatcher#getRenderer` | method | 1 |
| `net/minecraft/client/renderer/entity/EntityRenderer#createRenderState` | method | 1 |
| `net/minecraft/client/renderer/entity/EntityRendererProvider$Context#getEquipmentRenderer` | method | 1 |
| `net/minecraft/client/renderer/entity/LivingEntityRenderer#<init>` | method | 1 |
| `net/minecraft/client/renderer/entity/LivingEntityRenderer#getOverlayCoords` | method | 1 |
| `net/minecraft/client/renderer/entity/LivingEntityRenderer#getRenderType` | method | 1 |
| `net/minecraft/client/renderer/entity/LivingEntityRenderer#isBodyVisible` | method | 1 |
| `net/minecraft/client/renderer/entity/layers/EquipmentLayerRenderer#renderLayers` | method | 1 |
| `net/minecraft/client/renderer/entity/layers/HumanoidArmorLayer#shouldRender` | method | 1 |
| `net/minecraft/client/renderer/entity/layers/RenderLayer#<init>` | method | 1 |
| `net/minecraft/client/renderer/entity/player/AvatarRenderer#shouldShowName` | method | 1 |
| `net/minecraft/client/renderer/entity/player/AvatarRenderer#submitNameDisplay` | method | 1 |
| `net/minecraft/client/renderer/entity/state/AvatarRenderState#isDiscrete` | field | 1 |
| `net/minecraft/client/renderer/entity/state/AvatarRenderState#lightCoords` | field | 1 |
| `net/minecraft/client/renderer/entity/state/AvatarRenderState#nameTagAttachment` | field | 1 |
| `net/minecraft/client/renderer/entity/state/AvatarRenderState#showExtraEars` | field | 1 |
| `net/minecraft/client/renderer/entity/state/AvatarRenderState#showJacket` | field | 1 |
| `net/minecraft/client/renderer/entity/state/HumanoidRenderState#ageInTicks` | field | 1 |
| `net/minecraft/client/renderer/entity/state/HumanoidRenderState#ageScale` | field | 1 |
| `net/minecraft/client/renderer/entity/state/HumanoidRenderState#appearsGlowing` | method | 1 |
| `net/minecraft/client/renderer/entity/state/HumanoidRenderState#chestEquipment` | field | 2 |
| `net/minecraft/client/renderer/entity/state/HumanoidRenderState#entityType` | field | 1 |
| `net/minecraft/client/renderer/entity/state/HumanoidRenderState#getData` | method | 1 |
| `net/minecraft/client/renderer/entity/state/HumanoidRenderState#isBaby` | field | 2 |
| `net/minecraft/client/renderer/entity/state/HumanoidRenderState#isInvisibleToPlayer` | field | 1 |
| `net/minecraft/client/renderer/entity/state/HumanoidRenderState#outlineColor` | field | 2 |
| `net/minecraft/client/renderer/entity/state/HumanoidRenderState#setData` | method | 1 |
| `net/minecraft/client/renderer/entity/state/LivingEntityRenderState#boundingBoxHeight` | field | 1 |
| `net/minecraft/client/renderer/entity/state/LivingEntityRenderState#boundingBoxWidth` | field | 1 |
| `net/minecraft/client/renderer/entity/state/LivingEntityRenderState#isUpsideDown` | field | 1 |
| `net/minecraft/client/renderer/entity/state/LivingEntityRenderState#scale` | field | 1 |
| `net/minecraft/client/renderer/rendertype/RenderTypes#entityCutout` | method | 1 |
| `net/minecraft/client/renderer/texture/OverlayTexture#NO_OVERLAY` | field | 1 |
| `net/minecraft/client/resources/model/EquipmentClientInfo$LayerType#HUMANOID` | field | 1 |
| `net/minecraft/client/resources/model/EquipmentClientInfo$LayerType#HUMANOID_BABY` | field | 1 |
| `net/minecraft/client/resources/sounds/SimpleSoundInstance#forUI` | method | 1 |
| `net/minecraft/client/sounds/SoundManager#play` | method | 1 |
| `net/minecraft/commands/CommandSourceStack#getPlayerOrException` | method | 3 |
| `net/minecraft/commands/CommandSourceStack#getServer` | method | 1 |
| `net/minecraft/commands/CommandSourceStack#permissions` | method | 1 |
| `net/minecraft/commands/CommandSourceStack#sendFailure` | method | 2 |
| `net/minecraft/commands/CommandSourceStack#sendSuccess` | method | 1 |
| `net/minecraft/commands/CommandSourceStack#sendSystemMessage` | method | 1 |
| `net/minecraft/commands/Commands#argument` | method | 1 |
| `net/minecraft/commands/Commands#literal` | method | 1 |
| `net/minecraft/commands/SharedSuggestionProvider#suggest` | method | 1 |
| `net/minecraft/commands/arguments/EntityArgument#entity` | method | 1 |
| `net/minecraft/commands/arguments/EntityArgument#getEntity` | method | 1 |
| `net/minecraft/commands/arguments/StringRepresentableArgument#<init>` | method | 1 |
| `net/minecraft/core/ClientAsset$Texture#texturePath` | method | 1 |
| `net/minecraft/core/Holder#value` | method | 1 |
| `net/minecraft/core/Registry#getOrThrow` | method | 1 |
| `net/minecraft/core/RegistryAccess#lookupOrThrow` | method | 1 |
| `net/minecraft/core/UUIDUtil#STREAM_CODEC` | field | 4 |
| `net/minecraft/core/Vec3i#<init>` | method | 1 |
| `net/minecraft/core/Vec3i#getX` | method | 1 |
| `net/minecraft/core/Vec3i#getY` | method | 1 |
| `net/minecraft/core/Vec3i#getZ` | method | 1 |
| `net/minecraft/core/component/DataComponents#CUSTOM_DATA` | field | 2 |
| `net/minecraft/core/component/DataComponents#ENCHANTMENT_GLINT_OVERRIDE` | field | 1 |
| `net/minecraft/core/component/DataComponents#EQUIPPABLE` | field | 6 |
| `net/minecraft/core/component/DataComponents#TRIM` | field | 1 |
| `net/minecraft/core/registries/BuiltInRegistries#SOUND_EVENT` | field | 1 |
| `net/minecraft/core/registries/Registries#TRIM_MATERIAL` | field | 1 |
| `net/minecraft/core/registries/Registries#TRIM_PATTERN` | field | 1 |
| `net/minecraft/data/DataProvider#saveStable` | method | 1 |
| `net/minecraft/data/PackOutput#createPathProvider` | method | 1 |
| `net/minecraft/data/PackOutput$PathProvider#json` | method | 1 |
| `net/minecraft/data/PackOutput$Target#RESOURCE_PACK` | field | 1 |
| `net/minecraft/nbt/CompoundTag#contains` | method | 1 |
| `net/minecraft/nbt/CompoundTag#getCompound` | method | 1 |
| `net/minecraft/nbt/CompoundTag#remove` | method | 1 |
| `net/minecraft/nbt/CompoundTag#store` | method | 1 |
| `net/minecraft/nbt/NbtOps#INSTANCE` | field | 1 |
| `net/minecraft/network/Connection#getPacketContext` | method | 1 |
| `net/minecraft/network/chat/CommonComponents#ELLIPSIS` | field | 1 |
| `net/minecraft/network/chat/CommonComponents#EMPTY` | field | 1 |
| `net/minecraft/network/chat/CommonComponents#GUI_NO` | field | 1 |
| `net/minecraft/network/chat/CommonComponents#GUI_OK` | field | 1 |
| `net/minecraft/network/chat/CommonComponents#GUI_YES` | field | 1 |
| `net/minecraft/network/chat/CommonComponents#NEW_LINE` | field | 2 |
| `net/minecraft/network/chat/CommonComponents#SPACE` | field | 1 |
| `net/minecraft/network/chat/Component#copy` | method | 2 |
| `net/minecraft/network/chat/Component#empty` | method | 1 |
| `net/minecraft/network/chat/Component#getString` | method | 1 |
| `net/minecraft/network/chat/Component#getVisualOrderText` | method | 1 |
| `net/minecraft/network/chat/Component#literal` | method | 7 |
| `net/minecraft/network/chat/Component#translatable` | method | 8 |
| `net/minecraft/network/chat/Component#translatableWithFallback` | method | 2 |
| `net/minecraft/network/chat/ComponentUtils#formatList` | method | 2 |
| `net/minecraft/network/chat/MutableComponent#append` | method | 6 |
| `net/minecraft/network/chat/MutableComponent#getVisualOrderText` | method | 1 |
| `net/minecraft/network/chat/MutableComponent#withColor` | method | 9 |
| `net/minecraft/network/chat/MutableComponent#withStyle` | method | 3 |
| `net/minecraft/network/chat/Style#withBold` | method | 1 |
| `net/minecraft/network/chat/Style#withItalic` | method | 1 |
| `net/minecraft/network/chat/Style#withUnderlined` | method | 2 |
| `net/minecraft/network/chat/TextColor#AQUA` | field | 4 |
| `net/minecraft/network/chat/TextColor#BLUE` | field | 2 |
| `net/minecraft/network/chat/TextColor#DARK_GRAY` | field | 1 |
| `net/minecraft/network/chat/TextColor#DARK_PURPLE` | field | 1 |
| `net/minecraft/network/chat/TextColor#GOLD` | field | 2 |
| `net/minecraft/network/chat/TextColor#GRAY` | field | 5 |
| `net/minecraft/network/chat/TextColor#GREEN` | field | 5 |
| `net/minecraft/network/chat/TextColor#LIGHT_PURPLE` | field | 8 |
| `net/minecraft/network/chat/TextColor#RED` | field | 7 |
| `net/minecraft/network/chat/TextColor#WHITE` | field | 5 |
| `net/minecraft/network/chat/TextColor#fromRgb` | method | 1 |
| `net/minecraft/network/chat/TextColor#getValue` | method | 3 |
| `net/minecraft/network/chat/numbers/StyledFormat#PLAYER_LIST_DEFAULT` | field | 1 |
| `net/minecraft/network/codec/ByteBufCodecs#BOOL` | field | 1 |
| `net/minecraft/network/codec/ByteBufCodecs#FLOAT` | field | 1 |
| `net/minecraft/network/codec/ByteBufCodecs#STRING_UTF8` | field | 1 |
| `net/minecraft/network/codec/ByteBufCodecs#VAR_INT` | field | 3 |
| `net/minecraft/network/codec/ByteBufCodecs#collection` | method | 1 |
| `net/minecraft/network/codec/ByteBufCodecs#idMapper` | method | 4 |
| `net/minecraft/network/codec/ByteBufCodecs#map` | method | 1 |
| `net/minecraft/network/codec/StreamCodec#apply` | method | 1 |
| `net/minecraft/network/codec/StreamCodec#composite` | method | 11 |
| `net/minecraft/network/codec/StreamCodec#decode` | method | 3 |
| `net/minecraft/network/codec/StreamCodec#encode` | method | 3 |
| `net/minecraft/network/codec/StreamCodec#map` | method | 4 |
| `net/minecraft/network/protocol/common/custom/CustomPacketPayload$Type#<init>` | method | 1 |
| `net/minecraft/resources/FileToIdConverter#json` | method | 1 |
| `net/minecraft/resources/Identifier#fromNamespaceAndPath` | method | 1 |
| `net/minecraft/resources/Identifier#toLanguageKey` | method | 2 |
| `net/minecraft/resources/Identifier#toString` | method | 2 |
| `net/minecraft/resources/Identifier#withDefaultNamespace` | method | 1 |
| `net/minecraft/resources/ResourceKey#identifier` | method | 3 |
| `net/minecraft/server/MinecraftServer#getPlayerList` | method | 1 |
| `net/minecraft/server/Services#sessionService` | method | 2 |
| `net/minecraft/server/level/ServerLevel#addFreshEntity` | method | 1 |
| `net/minecraft/server/level/ServerLevel#getEntity` | method | 1 |
| `net/minecraft/server/level/ServerPlayer#connection` | field | 1 |
| `net/minecraft/server/level/ServerPlayer#equals` | method | 1 |
| `net/minecraft/server/level/ServerPlayer#getBlockX` | method | 1 |
| `net/minecraft/server/level/ServerPlayer#getBlockY` | method | 1 |
| `net/minecraft/server/level/ServerPlayer#getBlockZ` | method | 1 |
| `net/minecraft/server/level/ServerPlayer#getUUID` | method | 1 |
| `net/minecraft/server/level/ServerPlayer#level` | method | 2 |
| `net/minecraft/server/level/ServerPlayer#permissions` | method | 1 |
| `net/minecraft/server/level/ServerPlayer#registryAccess` | method | 1 |
| `net/minecraft/server/level/ServerPlayer#sendSystemMessage` | method | 1 |
| `net/minecraft/server/level/ServerPlayer#setItemSlot` | method | 1 |
| `net/minecraft/server/network/ConfigurationTask$Type#<init>` | method | 1 |
| `net/minecraft/server/network/ServerConfigurationPacketListenerImpl#addTask` | method | 1 |
| `net/minecraft/server/network/ServerConfigurationPacketListenerImpl#completeTask` | method | 1 |
| `net/minecraft/server/network/ServerGamePacketListenerImpl#connection` | field | 2 |
| `net/minecraft/server/network/ServerGamePacketListenerImpl#getPlayer` | method | 2 |
| `net/minecraft/server/packs/PackType#CLIENT_RESOURCES` | field | 1 |
| `net/minecraft/server/packs/resources/SimpleJsonResourceReloadListener#<init>` | method | 1 |
| `net/minecraft/server/packs/resources/SimpleJsonResourceReloadListener#prepare` | method | 1 |
| `net/minecraft/server/permissions/PermissionSet#hasPermission` | method | 2 |
| `net/minecraft/server/permissions/Permissions#COMMANDS_GAMEMASTER` | field | 2 |
| `net/minecraft/server/players/PlayerList#getPlayerCount` | method | 1 |
| `net/minecraft/server/players/PlayerList#getPlayers` | method | 1 |
| `net/minecraft/sounds/SoundEvent#createVariableRangeEvent` | method | 1 |
| `net/minecraft/sounds/SoundEvent#location` | method | 1 |
| `net/minecraft/sounds/SoundEvents#UI_BUTTON_CLICK` | field | 1 |
| `net/minecraft/sounds/SoundSource#PLAYERS` | field | 1 |
| `net/minecraft/util/ARGB#black` | method | 2 |
| `net/minecraft/util/ARGB#color` | method | 1 |
| `net/minecraft/util/ARGB#linearLerp` | method | 1 |
| `net/minecraft/util/ARGB#opaque` | method | 2 |
| `net/minecraft/util/ARGB#white` | method | 1 |
| `net/minecraft/util/ByIdMap#continuous` | method | 4 |
| `net/minecraft/util/ByIdMap$OutOfBoundsStrategy#CLAMP` | field | 1 |
| `net/minecraft/util/ByIdMap$OutOfBoundsStrategy#WRAP` | field | 3 |
| `net/minecraft/util/ExtraCodecs#VECTOR3F` | field | 1 |
| `net/minecraft/util/ExtraCodecs#floatRange` | method | 2 |
| `net/minecraft/util/ExtraCodecs#idResolverCodec` | method | 3 |
| `net/minecraft/util/GsonHelper#parse` | method | 1 |
| `net/minecraft/util/GsonHelper#writeValue` | method | 1 |
| `net/minecraft/util/Mth#ceil` | method | 2 |
| `net/minecraft/util/Mth#clampedLerp` | method | 1 |
| `net/minecraft/util/Mth#cos` | method | 2 |
| `net/minecraft/util/Mth#cube` | method | 1 |
| `net/minecraft/util/Mth#equal` | method | 1 |
| `net/minecraft/util/Mth#lerp` | method | 2 |
| `net/minecraft/util/Mth#randomBetween` | method | 1 |
| `net/minecraft/util/Mth#sin` | method | 1 |
| `net/minecraft/util/RandomSource#createThreadLocalInstance` | method | 1 |
| `net/minecraft/util/RandomSource#nextBoolean` | method | 1 |
| `net/minecraft/util/RandomSource#nextDouble` | method | 1 |
| `net/minecraft/util/RandomSource#nextFloat` | method | 1 |
| `net/minecraft/util/StringRepresentable#fromEnum` | method | 6 |
| `net/minecraft/util/TriState#CODEC` | field | 1 |
| `net/minecraft/util/TriState#DEFAULT` | field | 1 |
| `net/minecraft/util/TriState#FALSE` | field | 1 |
| `net/minecraft/util/TriState#TRUE` | field | 1 |
| `net/minecraft/util/TriState#toBoolean` | method | 1 |
| `net/minecraft/util/Util#fixedSize` | method | 1 |
| `net/minecraft/util/Util#getMillis` | method | 5 |
| `net/minecraft/util/Util#ioPool` | method | 2 |
| `net/minecraft/util/Util#make` | method | 5 |
| `net/minecraft/world/InteractionHand#asArm` | method | 1 |
| `net/minecraft/world/Nameable#getDisplayName` | method | 1 |
| `net/minecraft/world/effect/MobEffectUtil#hasWaterBreathing` | method | 1 |
| `net/minecraft/world/entity/Avatar#getRandom` | method | 1 |
| `net/minecraft/world/entity/Avatar#getX` | method | 1 |
| `net/minecraft/world/entity/Avatar#getY` | method | 1 |
| `net/minecraft/world/entity/Avatar#getZ` | method | 1 |
| `net/minecraft/world/entity/Avatar#level` | method | 2 |
| `net/minecraft/world/entity/Entity#getName` | method | 1 |
| `net/minecraft/world/entity/Entity#getStringUUID` | method | 1 |
| `net/minecraft/world/entity/Entity#getType` | method | 1 |
| `net/minecraft/world/entity/Entity#getVisualRotationYInDegrees` | method | 1 |
| `net/minecraft/world/entity/Entity#hasControllingPassenger` | method | 1 |
| `net/minecraft/world/entity/Entity#yRotO` | field | 1 |
| `net/minecraft/world/entity/EntityTypes#ARMOR_STAND` | field | 1 |
| `net/minecraft/world/entity/EquipmentSlot#CHEST` | field | 6 |
| `net/minecraft/world/entity/EquipmentSlot#FEET` | field | 1 |
| `net/minecraft/world/entity/EquipmentSlot#HEAD` | field | 1 |
| `net/minecraft/world/entity/EquipmentSlot#LEGS` | field | 1 |
| `net/minecraft/world/entity/EquipmentSlotGroup#CHEST` | field | 1 |
| `net/minecraft/world/entity/HumanoidArm#RIGHT` | field | 1 |
| `net/minecraft/world/entity/HumanoidArm#getOpposite` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#<init>` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#blockPosition` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#getDeltaMovement` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#getItemBySlot` | method | 3 |
| `net/minecraft/world/entity/LivingEntity#getMainArm` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#getPose` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#getUUID` | method | 2 |
| `net/minecraft/world/entity/LivingEntity#getVehicle` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#getVisualRotationYInDegrees` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#handleDamageEvent` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#isSwinging` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#isUnderWater` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#level` | method | 2 |
| `net/minecraft/world/entity/LivingEntity#playSound` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#position` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#swingState` | field | 1 |
| `net/minecraft/world/entity/LivingEntity#tick` | method | 1 |
| `net/minecraft/world/entity/LivingEntity#tickCount` | field | 1 |
| `net/minecraft/world/entity/LivingEntity#walkAnimation` | field | 1 |
| `net/minecraft/world/entity/LivingEntity#yBodyRot` | field | 1 |
| `net/minecraft/world/entity/LivingEntity#yBodyRotO` | field | 1 |
| `net/minecraft/world/entity/LivingEntity$SwingDescription#durationTicks` | method | 1 |
| `net/minecraft/world/entity/LivingEntity$SwingDescription#hand` | method | 1 |
| `net/minecraft/world/entity/LivingEntity$SwingState#currentSwing` | field | 1 |
| `net/minecraft/world/entity/LivingEntity$SwingState#ticks` | field | 1 |
| `net/minecraft/world/entity/Pose#CROUCHING` | field | 1 |
| `net/minecraft/world/entity/Pose#SLEEPING` | field | 1 |
| `net/minecraft/world/entity/WalkAnimationState#position` | method | 1 |
| `net/minecraft/world/entity/WalkAnimationState#speed` | method | 1 |
| `net/minecraft/world/entity/animal/camel/Camel#refuseToMove` | method | 1 |
| `net/minecraft/world/entity/animal/equine/AbstractHorse#getAge` | method | 1 |
| `net/minecraft/world/entity/animal/equine/AbstractHorse#getDeltaMovement` | method | 1 |
| `net/minecraft/world/entity/animal/equine/AbstractHorse#isSaddled` | method | 1 |
| `net/minecraft/world/entity/animal/pig/Pig#getAge` | method | 1 |
| `net/minecraft/world/entity/animal/pig/Pig#getDeltaMovement` | method | 1 |
| `net/minecraft/world/entity/decoration/ArmorStand#<init>` | method | 1 |
| `net/minecraft/world/entity/decoration/ArmorStand#brokenByAnything` | method | 1 |
| `net/minecraft/world/entity/decoration/ArmorStand#setItemSlot` | method | 2 |
| `net/minecraft/world/entity/decoration/ArmorStand#swapItem` | method | 2 |
| `net/minecraft/world/entity/decoration/Mannequin#getAttached` | method | 1 |
| `net/minecraft/world/entity/decoration/Mannequin#getUUID` | method | 1 |
| `net/minecraft/world/entity/decoration/Mannequin#level` | method | 1 |
| `net/minecraft/world/entity/decoration/Mannequin#setAttached` | method | 1 |
| `net/minecraft/world/entity/monster/Strider#getBbHeight` | method | 1 |
| `net/minecraft/world/entity/monster/Strider#walkAnimation` | field | 1 |
| `net/minecraft/world/entity/player/Player#isModelPartShown` | method | 1 |
| `net/minecraft/world/entity/player/Player#level` | method | 1 |
| `net/minecraft/world/entity/player/Player#setItemInHand` | method | 1 |
| `net/minecraft/world/entity/player/PlayerModelPart#JACKET` | field | 1 |
| `net/minecraft/world/entity/player/PlayerSkin#body` | method | 1 |
| `net/minecraft/world/entity/vehicle/boat/Boat#getRowingTime` | method | 1 |
| `net/minecraft/world/entity/vehicle/minecart/Minecart#getDeltaMovement` | method | 1 |
| `net/minecraft/world/item/ItemStack#<init>` | method | 1 |
| `net/minecraft/world/item/ItemStack#addAttributeTooltips` | method | 1 |
| `net/minecraft/world/item/ItemStack#forEachModifier` | method | 1 |
| `net/minecraft/world/item/ItemStack#get` | method | 7 |
| `net/minecraft/world/item/ItemStack#has` | method | 1 |
| `net/minecraft/world/item/ItemStack#isEmpty` | method | 4 |
| `net/minecraft/world/item/ItemStack#set` | method | 1 |
| `net/minecraft/world/item/Items#IRON_BOOTS` | field | 1 |
| `net/minecraft/world/item/Items#IRON_CHESTPLATE` | field | 1 |
| `net/minecraft/world/item/Items#IRON_HELMET` | field | 1 |
| `net/minecraft/world/item/Items#IRON_LEGGINGS` | field | 1 |
| `net/minecraft/world/item/component/CustomData#copyTag` | method | 1 |
| `net/minecraft/world/item/component/CustomData#update` | method | 1 |
| `net/minecraft/world/item/component/ItemAttributeModifiers#ATTRIBUTE_MODIFIER_FORMAT` | field | 1 |
| `net/minecraft/world/item/component/ResolvableProfile#createUnresolved` | method | 1 |
| `net/minecraft/world/item/equipment/ArmorMaterial#assetId` | method | 1 |
| `net/minecraft/world/item/equipment/Equippable#assetId` | method | 3 |
| `net/minecraft/world/item/equipment/Equippable#slot` | method | 1 |
| `net/minecraft/world/item/equipment/trim/ArmorTrim#<init>` | method | 1 |
| `net/minecraft/world/item/equipment/trim/TrimMaterials#AMETHYST` | field | 1 |
| `net/minecraft/world/item/equipment/trim/TrimPatterns#COAST` | field | 1 |
| `net/minecraft/world/level/Level#getBlockState` | method | 1 |
| `net/minecraft/world/level/Level#getEntity` | method | 2 |
| `net/minecraft/world/level/Level#isClientSide` | method | 4 |
| `net/minecraft/world/level/Level#playLocalSound` | method | 1 |
| `net/minecraft/world/level/block/Block#popResource` | method | 1 |
| `net/minecraft/world/level/block/Blocks#BUBBLE_COLUMN` | field | 1 |
| `net/minecraft/world/level/block/state/BlockState#is` | method | 1 |
| `net/minecraft/world/phys/Vec3#<init>` | method | 1 |
| `net/minecraft/world/phys/Vec3#lengthSqr` | method | 1 |
| `net/minecraft/world/phys/Vec3#subtract` | method | 1 |
| `net/minecraft/world/phys/Vec3#x` | field | 1 |
| `net/minecraft/world/phys/Vec3#y` | field | 2 |
| `net/minecraft/world/phys/Vec3#z` | field | 1 |
| `net/minecraft/world/scores/DisplaySlot#LIST` | field | 1 |
| `net/minecraft/world/scores/Objective#getRenderType` | method | 1 |
| `net/minecraft/world/scores/Objective#numberFormatOrDefault` | method | 1 |
| `net/minecraft/world/scores/PlayerTeam#formatNameForTeam` | method | 1 |
| `net/minecraft/world/scores/ReadOnlyScoreInfo#formatValue` | method | 1 |
| `net/minecraft/world/scores/ScoreHolder#fromGameProfile` | method | 1 |
| `net/minecraft/world/scores/Scoreboard#getDisplayObjective` | method | 1 |
| `net/minecraft/world/scores/Scoreboard#getPlayerScoreInfo` | method | 1 |
| `net/minecraft/world/scores/criteria/ObjectiveCriteria$RenderType#HEARTS` | field | 1 |

</details>

