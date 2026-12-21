# Java translated to Rust

Translated 46 of 862 methods (1 more is done another way in Horizon) and 50 of 195 static fields to Rust (1 of those call the game, through Horizon's helpers); 0 of 7 Fabric event handlers. It's in `runtime.rs`, under `pub mod java`; code that calls the game is in `game_side.rs`.

Each method is translated whole or not at all. A method that can't be (it uses Minecraft, a lambda, null...) is left out with its reason, and so is every method that calls it.

## Why methods were left out

| Cause | Methods | For example |
|---|---|---|
| Calls or uses other code that isn't translated | 640 | `WildfireClientAPI.players(0)`: it uses EntityCache, which isn't translated (it's an interface) |
| Other Java this translator doesn't handle yet | 121 | `WildfireClientAPI.getConfig(1)`: its body couldn't be read: expected `:` but found `player` (line 38) |
| Uses Minecraft classes (needs Horizon's game API) | 33 | `CloudUtils.checkForSessionTampering(0)`: it uses Minecraft's `SessionService` |
| Uses Java collections other than List (Map, Set...) | 10 | `CloudSync.getProfile(1)`: it uses `UUID` (java.util) |
| Uses other libraries | 4 | `UVQuad.fromIntList(1)`: it calls `Preconditions` (com.google.common.base).checkArgument |
| Calls the game where Horizon has no helper yet | 3 | `IFancyFontRenderer.prepScrollingString(9)`: it calls Minecraft's GuiGraphics.enableScissor (no Horizon helper for it yet) |
| Done another way in Horizon | 1 | `ModMenuIntegration.getModConfigScreenFactory(0)`: done another way in Horizon: the mod's page in Options > Mods (its settings buttons) |
| Shares one object between names (Java references) | 1 | `BothBreastsPhysics.BothBreastsPhysics(2)`: it stores a second reference to an object (Rust would need it copied or shared) |
| Uses Fabric API | 1 | `FabricSync.registerClient(0)`: it uses Fabric's `ClientConfigurationConnectionEvents`.INIT |
| Uses JOML maths (vectors, matrices) | 1 | `IFancyFontRenderer.prepTextScale(5)`: it uses `Matrix3x2fStack` (org.joml) |
| Uses inheritance (extends, implements, instanceof) | 1 | `WildfireClientEventHandler.renderHud(2)`: `instanceof` |

## Close, not the same

Where the Rust does a little less than the Java, because Horizon doesn't have something:

- BreastDataComponent.removeFromStack: the item's custom data is treated as absent (Horizon doesn't keep it)

## Fabric event handlers

| Handler | Hook | Result |
|---|---|---|
| com/wildfire/fabric/client/WildfireGenderClientFabric.java:40 | `command` | not translated: its command tree: no `dispatcher.register(..)` the converter could read |
| com/wildfire/fabric/client/WildfireGenderClientFabric.java:69 | `tick` | not translated: it calls WildfireClientEventHandler.onClientTick, which isn't translated |
| com/wildfire/fabric/client/WildfireGenderClientFabric.java:69 | `disconnect` | not translated: it calls WildfireClientEventHandler.clientDisconnect, which isn't translated |
| com/wildfire/fabric/client/WildfireGenderClientFabric.java:69 | `join` | not translated: it calls WildfireClientEventHandler.clientJoin, which isn't translated |
| com/wildfire/fabric/client/WildfireGenderClientFabric.java:69 | `hud` | not translated: it calls WildfireClientEventHandler.renderHud, which isn't translated |
| com/wildfire/fabric/client/WildfireGenderClientFabric.java:69 | `tick` | not translated: it calls SyncedPlayerList.onTick, which isn't translated |
| com/wildfire/fabric/client/WildfireGenderClientFabric.java:40 | `init` | not translated: it calls WildfireGenderClient.tryMigrate, which isn't translated |

## Every class


### `com/wildfire/api/client/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/api/data/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/api/impl/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/api/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/api/server/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/api/uvs/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/client/cloud/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/client/command/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/client/config/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/client/contributors/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/client/gui/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/client/gui/screen/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/client/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/client/physics/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/client/render/debug/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/client/render/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/client/resources/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/command/mannequins/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/command/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/config/enums/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/config/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/config/validator/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/config/value/ConfigKey.java`: couldn't be read: expected a name but found `{` (line 39)


### `com/wildfire/common/config/value/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/entities/armorstands/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/entities/avatars/AvatarConfig.java`: couldn't be read: expected `;` but found `>` (line 37)


### `com/wildfire/common/entities/avatars/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/entities/Breasts.java`: couldn't be read: expected `;` but found `.` (line 140)


### `com/wildfire/common/entities/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/entities/players/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/mixins/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/networking/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/networking/packets/hello/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/networking/packets/mannequins/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/networking/packets/sync/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/common/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/fabric/client/compat/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/fabric/client/mixins/accessors/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/fabric/client/mixins/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/fabric/client/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/fabric/common/networking/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `com/wildfire/fabric/common/package-info.java`: couldn't be read: expected a class at `package` (line 2)


### `WildfireClientAPI`

- [ ] `WildfireClientAPI.PLAYERS`: it uses EntityCache, which isn't translated (it's an interface) (com/wildfire/api/client/WildfireClientAPI.java:22)
- [ ] `WildfireClientAPI.ARMOR_STANDS`: it uses EntityCache, which isn't translated (it's an interface) (com/wildfire/api/client/WildfireClientAPI.java:30)
- [ ] `WildfireClientAPI.MANNEQUINS`: it uses EntityCache, which isn't translated (it's an interface) (com/wildfire/api/client/WildfireClientAPI.java:31)
- [x] `WildfireClientAPI.WildfireClientAPI(0)` (com/wildfire/api/client/WildfireClientAPI.java:33)
- [ ] `WildfireClientAPI.getConfig(1)`: its body couldn't be read: expected `:` but found `player` (line 38) (com/wildfire/api/client/WildfireClientAPI.java:36)
- [ ] `WildfireClientAPI.players(0)`: it uses EntityCache, which isn't translated (it's an interface) (com/wildfire/api/client/WildfireClientAPI.java:45)
- [ ] `WildfireClientAPI.mannequins(0)`: it uses EntityCache, which isn't translated (it's an interface) (com/wildfire/api/client/WildfireClientAPI.java:49)
- [ ] `WildfireClientAPI.armorStands(0)`: it uses EntityCache, which isn't translated (it's an interface) (com/wildfire/api/client/WildfireClientAPI.java:53)

### `GenderArmorProvider`: it implements Minecraft's `DataProvider`

- [x] `GenderArmorProvider.PREFIX` (com/wildfire/api/data/GenderArmorProvider.java:22)
- [ ] `GenderArmorProvider.GenderArmorProvider(3)`: its class isn't translated (it implements Minecraft's `DataProvider`) (com/wildfire/api/data/GenderArmorProvider.java:27)
- [ ] `GenderArmorProvider.GenderArmorProvider(2)`: its class isn't translated (it implements Minecraft's `DataProvider`) (com/wildfire/api/data/GenderArmorProvider.java:32)
- [ ] `GenderArmorProvider.getName(0)`: its class isn't translated (it implements Minecraft's `DataProvider`) (com/wildfire/api/data/GenderArmorProvider.java:37)
- [ ] `GenderArmorProvider.run(1)`: its class isn't translated (it implements Minecraft's `DataProvider`) (com/wildfire/api/data/GenderArmorProvider.java:41)
- [ ] `GenderArmorProvider.addDefaults(1)`: it has no body (com/wildfire/api/data/GenderArmorProvider.java:54)
- [ ] `GenderArmorProvider.add(2)`: its class isn't translated (it implements Minecraft's `DataProvider`) (com/wildfire/api/data/GenderArmorProvider.java:56)
- [ ] `GenderArmorProvider.add(2)`: its class isn't translated (it implements Minecraft's `DataProvider`) (com/wildfire/api/data/GenderArmorProvider.java:60)
- [ ] `GenderArmorProvider.add(2)`: its class isn't translated (it implements Minecraft's `DataProvider`) (com/wildfire/api/data/GenderArmorProvider.java:64)

### `EntityCache`: it's an interface

- [ ] `EntityCache.get(1)`: its class isn't translated (it's an interface) (com/wildfire/api/EntityCache.java:12)
- [ ] `EntityCache.getOrCreate(1)`: its class isn't translated (it's an interface) (com/wildfire/api/EntityCache.java:16)
- [ ] `EntityCache.get(1)`: its class isn't translated (it's an interface) (com/wildfire/api/EntityCache.java:20)
- [ ] `EntityCache.getOrCreate(1)`: its class isn't translated (it's an interface) (com/wildfire/api/EntityCache.java:22)
- [ ] `EntityCache.invalidate(1)`: its class isn't translated (it's an interface) (com/wildfire/api/EntityCache.java:24)
- [ ] `EntityCache.invalidate(1)`: its class isn't translated (it's an interface) (com/wildfire/api/EntityCache.java:29)
- [ ] `EntityCache.invalidateAll(0)`: it has no body (com/wildfire/api/EntityCache.java:32)
- [ ] `EntityCache.invalidateIf(1)`: it has no body (com/wildfire/api/EntityCache.java:35)

### `Gender`: its constants carry values

- [ ] `Gender.BY_ID`: it uses Gender, which isn't translated (its constants carry values) (com/wildfire/api/Gender.java:21)
- [ ] `Gender.CODEC`: it uses Minecraft's `Codec` (com/wildfire/api/Gender.java:22)
- [ ] `Gender.BY_ID_CODEC`: it uses Minecraft's `Codec` (com/wildfire/api/Gender.java:23)
- [ ] `Gender.CODEC_OR_LEGACY`: it uses Minecraft's `Codec` (com/wildfire/api/Gender.java:24)
- [ ] `Gender.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/api/Gender.java:25)
- [ ] `Gender.Gender(4)`: its class isn't translated (its constants carry values) (com/wildfire/api/Gender.java:31)
- [ ] `Gender.getSerializedName(0)`: its class isn't translated (its constants carry values) (com/wildfire/api/Gender.java:38)
- [ ] `Gender.getTranslatedName(0)`: its class isn't translated (its constants carry values) (com/wildfire/api/Gender.java:42)
- [ ] `Gender.canHaveBreasts(0)`: its class isn't translated (its constants carry values) (com/wildfire/api/Gender.java:47)
- [ ] `Gender.next(0)`: its class isn't translated (its constants carry values) (com/wildfire/api/Gender.java:51)
- [ ] `Gender.getTranslationKey(0)`: its class isn't translated (its constants carry values) (com/wildfire/api/Gender.java:59)

### `IBreastArmorTexture`: it's an interface

- [ ] `IBreastArmorTexture.textureSize(0)`: its class isn't translated (it's an interface) (com/wildfire/api/IBreastArmorTexture.java:62)
- [ ] `IBreastArmorTexture.dimensions(0)`: its class isn't translated (it's an interface) (com/wildfire/api/IBreastArmorTexture.java:66)
- [ ] `IBreastArmorTexture.leftUv(0)`: its class isn't translated (it's an interface) (com/wildfire/api/IBreastArmorTexture.java:71)
- [ ] `IBreastArmorTexture.rightUv(0)`: its class isn't translated (it's an interface) (com/wildfire/api/IBreastArmorTexture.java:76)
- [ ] `IBreastArmorTexture.uvs(0)`: its class isn't translated (it's an interface) (com/wildfire/api/IBreastArmorTexture.java:81)

### `IGenderArmor`: it's an interface

- [ ] `IGenderArmor.coversBreasts(0)`: its class isn't translated (it's an interface) (com/wildfire/api/IGenderArmor.java:48)
- [ ] `IGenderArmor.alwaysHidesBreasts(0)`: its class isn't translated (it's an interface) (com/wildfire/api/IGenderArmor.java:52)
- [ ] `IGenderArmor.physicsResistance(0)`: its class isn't translated (it's an interface) (com/wildfire/api/IGenderArmor.java:56)
- [ ] `IGenderArmor.tightness(0)`: its class isn't translated (it's an interface) (com/wildfire/api/IGenderArmor.java:60)
- [ ] `IGenderArmor.armorStandsCopySettings(0)`: its class isn't translated (it's an interface) (com/wildfire/api/IGenderArmor.java:64)
- [ ] `IGenderArmor.texture(0)`: its class isn't translated (it's an interface) (com/wildfire/api/IGenderArmor.java:68)

### `BreastArmorTexture`: it implements `IBreastArmorTexture` (com.wildfire.api)

- [ ] `BreastArmorTexture.BreastArmorTexture(2)`: its class isn't translated (it implements `IBreastArmorTexture` (com.wildfire.api)) (com/wildfire/api/impl/BreastArmorTexture.java:7)
- [ ] `BreastArmorTexture.textureSize(0)`: its class isn't translated (it implements `IBreastArmorTexture` (com.wildfire.api)) (com/wildfire/api/impl/BreastArmorTexture.java:7)
- [ ] `BreastArmorTexture.uvs(0)`: its class isn't translated (it implements `IBreastArmorTexture` (com.wildfire.api)) (com/wildfire/api/impl/BreastArmorTexture.java:7)

### `EntityCacheImpl`: it's generic

- [ ] `EntityCacheImpl.EntityCacheImpl(2)`: its class isn't translated (it's generic) (com/wildfire/api/impl/EntityCacheImpl.java:22)
- [ ] `EntityCacheImpl.EntityCacheImpl(2)`: its class isn't translated (it's generic) (com/wildfire/api/impl/EntityCacheImpl.java:30)
- [ ] `EntityCacheImpl.EntityCacheImpl(1)`: its class isn't translated (it's generic) (com/wildfire/api/impl/EntityCacheImpl.java:34)
- [ ] `EntityCacheImpl.get(1)`: its class isn't translated (it's generic) (com/wildfire/api/impl/EntityCacheImpl.java:38)
- [ ] `EntityCacheImpl.getOrCreate(1)`: its class isn't translated (it's generic) (com/wildfire/api/impl/EntityCacheImpl.java:43)
- [ ] `EntityCacheImpl.invalidate(1)`: its class isn't translated (it's generic) (com/wildfire/api/impl/EntityCacheImpl.java:48)
- [ ] `EntityCacheImpl.invalidateAll(0)`: its class isn't translated (it's generic) (com/wildfire/api/impl/EntityCacheImpl.java:53)
- [ ] `EntityCacheImpl.invalidateIf(1)`: its class isn't translated (it's generic) (com/wildfire/api/impl/EntityCacheImpl.java:58)
- [ ] `EntityCacheImpl.cache(0)`: its class isn't translated (it's generic) (com/wildfire/api/impl/EntityCacheImpl.java:63)

### `GenderArmor`: it implements `IGenderArmor` (com.wildfire.api)

- [ ] `GenderArmor.GenderArmor(6)`: its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)) (com/wildfire/api/impl/GenderArmor.java:6)
- [ ] `GenderArmor.GenderArmor(2)`: its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)) (com/wildfire/api/impl/GenderArmor.java:9)
- [ ] `GenderArmor.GenderArmor(3)`: its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)) (com/wildfire/api/impl/GenderArmor.java:13)
- [ ] `GenderArmor.physicsResistance(0)`: its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)) (com/wildfire/api/impl/GenderArmor.java:6)
- [ ] `GenderArmor.tightness(0)`: its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)) (com/wildfire/api/impl/GenderArmor.java:6)
- [ ] `GenderArmor.coversBreasts(0)`: its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)) (com/wildfire/api/impl/GenderArmor.java:6)
- [ ] `GenderArmor.alwaysHidesBreasts(0)`: its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)) (com/wildfire/api/impl/GenderArmor.java:6)
- [ ] `GenderArmor.armorStandsCopySettings(0)`: its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)) (com/wildfire/api/impl/GenderArmor.java:6)
- [ ] `GenderArmor.texture(0)`: its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)) (com/wildfire/api/impl/GenderArmor.java:6)

### `NamedEnum`: it's an interface

- [ ] `NamedEnum.getTranslatedName(0)`: it has no body (com/wildfire/api/NamedEnum.java:6)

### `WildfireServerAPI`

- [ ] `WildfireServerAPI.PLAYERS`: it uses EntityCache, which isn't translated (it's an interface) (com/wildfire/api/server/WildfireServerAPI.java:15)
- [ ] `WildfireServerAPI.AVATARS`: it uses EntityCache, which isn't translated (it's an interface) (com/wildfire/api/server/WildfireServerAPI.java:16)
- [x] `WildfireServerAPI.WildfireServerAPI(0)` (com/wildfire/api/server/WildfireServerAPI.java:18)
- [ ] `WildfireServerAPI.getConfig(1)`: its body couldn't be read: expected `:` but found `player` (line 23) (com/wildfire/api/server/WildfireServerAPI.java:21)
- [ ] `WildfireServerAPI.getConfigIfPresent(1)`: its body couldn't be read: expected `:` but found `player` (line 31) (com/wildfire/api/server/WildfireServerAPI.java:29)
- [ ] `WildfireServerAPI.players(0)`: it uses EntityCache, which isn't translated (it's an interface) (com/wildfire/api/server/WildfireServerAPI.java:37)
- [ ] `WildfireServerAPI.mannequins(0)`: it uses EntityCache, which isn't translated (it's an interface) (com/wildfire/api/server/WildfireServerAPI.java:41)

### `BreastTypes`

- [ ] `BreastTypes.isLeft(0)`: `this` used as a value (com/wildfire/api/uvs/BreastTypes.java:9)

### `FaceDirection`: its constants carry values

- [ ] `FaceDirection.CODEC`: it uses Minecraft's `Codec` (com/wildfire/api/uvs/FaceDirection.java:13)
- [ ] `FaceDirection.FaceDirection(1)`: its class isn't translated (its constants carry values) (com/wildfire/api/uvs/FaceDirection.java:16)
- [ ] `FaceDirection.getSerializedName(0)`: its class isn't translated (its constants carry values) (com/wildfire/api/uvs/FaceDirection.java:20)
- [ ] `FaceDirection.getTranslationKey(0)`: its class isn't translated (its constants carry values) (com/wildfire/api/uvs/FaceDirection.java:24)

### `UVDirection`: its constants carry values

- [ ] `UVDirection.BY_ID`: it uses UVDirection, which isn't translated (its constants carry values) (com/wildfire/api/uvs/UVDirection.java:29)
- [ ] `UVDirection.CODEC`: it uses Minecraft's `Codec` (com/wildfire/api/uvs/UVDirection.java:30)
- [ ] `UVDirection.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/api/uvs/UVDirection.java:31)
- [ ] `UVDirection.UVDirection(3)`: its class isn't translated (its constants carry values) (com/wildfire/api/uvs/UVDirection.java:33)
- [ ] `UVDirection.getFaceColor(1)`: its class isn't translated (its constants carry values) (com/wildfire/api/uvs/UVDirection.java:40)
- [ ] `UVDirection.getUnitVector(0)`: its class isn't translated (its constants carry values) (com/wildfire/api/uvs/UVDirection.java:44)
- [ ] `UVDirection.getDirection(1)`: its class isn't translated (its constants carry values) (com/wildfire/api/uvs/UVDirection.java:48)
- [ ] `UVDirection.getDirectionText(1)`: its class isn't translated (its constants carry values) (com/wildfire/api/uvs/UVDirection.java:57)
- [ ] `UVDirection.getShortTranslationKey(0)`: its class isn't translated (its constants carry values) (com/wildfire/api/uvs/UVDirection.java:61)
- [ ] `UVDirection.getShortName(0)`: its class isn't translated (its constants carry values) (com/wildfire/api/uvs/UVDirection.java:65)
- [ ] `UVDirection.getSerializedName(0)`: its class isn't translated (its constants carry values) (com/wildfire/api/uvs/UVDirection.java:69)

### `UVLayout`: it uses `EnumMap` (java.util)

- [ ] `UVLayout.CODEC`: it uses Minecraft's `Codec` (com/wildfire/api/uvs/UVLayout.java:15)
- [ ] `UVLayout.MUTABLE_CONFIG_CODEC`: it uses Minecraft's `Codec` (com/wildfire/api/uvs/UVLayout.java:16)
- [ ] `UVLayout.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/api/uvs/UVLayout.java:17)
- [ ] `UVLayout.UVLayout(1)`: its class isn't translated (it uses `EnumMap` (java.util)) (com/wildfire/api/uvs/UVLayout.java:23)
- [ ] `UVLayout.UVLayout(5)`: its class isn't translated (it uses `EnumMap` (java.util)) (com/wildfire/api/uvs/UVLayout.java:28)
- [ ] `UVLayout.UVLayout(0)`: its class isn't translated (it uses `EnumMap` (java.util)) (com/wildfire/api/uvs/UVLayout.java:36)
- [ ] `UVLayout.fillMissing(0)`: its class isn't translated (it uses `EnumMap` (java.util)) (com/wildfire/api/uvs/UVLayout.java:40)
- [ ] `UVLayout.put(2)`: its class isn't translated (it uses `EnumMap` (java.util)) (com/wildfire/api/uvs/UVLayout.java:48)
- [ ] `UVLayout.get(1)`: its class isn't translated (it uses `EnumMap` (java.util)) (com/wildfire/api/uvs/UVLayout.java:52)
- [ ] `UVLayout.has(1)`: its class isn't translated (it uses `EnumMap` (java.util)) (com/wildfire/api/uvs/UVLayout.java:56)
- [ ] `UVLayout.getQuads(0)`: its class isn't translated (it uses `EnumMap` (java.util)) (com/wildfire/api/uvs/UVLayout.java:60)
- [ ] `UVLayout.getAllSides(0)`: its class isn't translated (it uses `EnumMap` (java.util)) (com/wildfire/api/uvs/UVLayout.java:67)
- [ ] `UVLayout.copy(0)`: its class isn't translated (it uses `EnumMap` (java.util)) (com/wildfire/api/uvs/UVLayout.java:71)
- [ ] `UVLayout.equals(1)`: its class isn't translated (it uses `EnumMap` (java.util)) (com/wildfire/api/uvs/UVLayout.java:77)
- [ ] `UVLayout.hashCode(0)`: its class isn't translated (it uses `EnumMap` (java.util)) (com/wildfire/api/uvs/UVLayout.java:86)
- [ ] `UVLayout.createImmutable(1)`: it uses Immutable, which isn't translated (it extends `UVLayout`) (com/wildfire/api/uvs/UVLayout.java:91)

### `UVLayout.Immutable`: it extends `UVLayout`

- [ ] `UVLayout.Immutable.Immutable(1)`: its class isn't translated (it extends `UVLayout`) (com/wildfire/api/uvs/UVLayout.java:96)
- [ ] `UVLayout.Immutable.put(2)`: its class isn't translated (it extends `UVLayout`) (com/wildfire/api/uvs/UVLayout.java:100)

### `UVMap`: it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))

- [ ] `UVMap.CODEC`: it uses Minecraft's `Codec` (com/wildfire/api/uvs/UVMap.java:7)
- [ ] `UVMap.UVMap(2)`: its class isn't translated (it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))) (com/wildfire/api/uvs/UVMap.java:6)
- [ ] `UVMap.left(0)`: its class isn't translated (it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))) (com/wildfire/api/uvs/UVMap.java:6)
- [ ] `UVMap.right(0)`: its class isn't translated (it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))) (com/wildfire/api/uvs/UVMap.java:6)

### `UVQuad`

- [x] `UVQuad.UNUSED` (com/wildfire/api/uvs/UVQuad.java:12)
- [ ] `UVQuad.CODEC`: it uses Minecraft's `Codec` (com/wildfire/api/uvs/UVQuad.java:13)
- [ ] `UVQuad.LEGACY_CONFIG_CODEC`: it uses Minecraft's `Codec` (com/wildfire/api/uvs/UVQuad.java:14)
- [ ] `UVQuad.OR_LEGACY`: it uses Minecraft's `Codec` (com/wildfire/api/uvs/UVQuad.java:23)
- [ ] `UVQuad.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/api/uvs/UVQuad.java:24)
- [x] `UVQuad.UVQuad(4)` (com/wildfire/api/uvs/UVQuad.java:11)
- [x] `UVQuad.addX1(1)` (com/wildfire/api/uvs/UVQuad.java:28)
- [x] `UVQuad.addY1(1)` (com/wildfire/api/uvs/UVQuad.java:32)
- [x] `UVQuad.addX2(1)` (com/wildfire/api/uvs/UVQuad.java:36)
- [x] `UVQuad.addY2(1)` (com/wildfire/api/uvs/UVQuad.java:40)
- [x] `UVQuad.toIntList(0)` (com/wildfire/api/uvs/UVQuad.java:44)
- [ ] `UVQuad.fromIntList(1)`: it calls `Preconditions` (com.google.common.base).checkArgument (com/wildfire/api/uvs/UVQuad.java:48)
- [x] `UVQuad.x1(0)` (com/wildfire/api/uvs/UVQuad.java:11)
- [x] `UVQuad.y1(0)` (com/wildfire/api/uvs/UVQuad.java:11)
- [x] `UVQuad.x2(0)` (com/wildfire/api/uvs/UVQuad.java:11)
- [x] `UVQuad.y2(0)` (com/wildfire/api/uvs/UVQuad.java:11)

### `WildfireAPI`

- [x] `WildfireAPI.MODID` (com/wildfire/api/WildfireAPI.java:11)
- [ ] `WildfireAPI.VEC2I_LEGACY_CODEC`: it uses Minecraft's `Codec` (com/wildfire/api/WildfireAPI.java:12)
- [ ] `WildfireAPI.VECTOR_2I_CODEC`: it uses Minecraft's `Codec` (com/wildfire/api/WildfireAPI.java:15)
- [x] `WildfireAPI.WildfireAPI(0)` (com/wildfire/api/WildfireAPI.java:19)

### `ClientHelper`: it's an interface

- [ ] `ClientHelper.femaleHurt(0)`: it has no body (com/wildfire/client/ClientHelper.java:16)
- [ ] `ClientHelper.hurtSound(1)`: its class isn't translated (it's an interface) (com/wildfire/client/ClientHelper.java:18)
- [ ] `ClientHelper.getRenderState(1)`: it has no body (com/wildfire/client/ClientHelper.java:29)
- [ ] `ClientHelper.shouldOverlayHurtSound(1)`: its class isn't translated (it's an interface) (com/wildfire/client/ClientHelper.java:31)

### `BulkFetch`: it uses `UUID` (java.util)

- [ ] `BulkFetch.BulkFetch(2)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/BulkFetch.java:7)
- [ ] `BulkFetch.success(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/BulkFetch.java:7)
- [ ] `BulkFetch.users(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/BulkFetch.java:7)

### `CloudAuth`: it uses `UUID` (java.util)

- [x] `CloudAuth.AUTH_INVALIDATION_ADJUSTMENT` (com/wildfire/client/cloud/CloudAuth.java:9)
- [ ] `CloudAuth.CloudAuth(4)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/CloudAuth.java:8)
- [ ] `CloudAuth.isExpired(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/CloudAuth.java:11)
- [ ] `CloudAuth.isInvalidForClientPlayer(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/CloudAuth.java:15)
- [ ] `CloudAuth.success(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/CloudAuth.java:8)
- [ ] `CloudAuth.token(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/CloudAuth.java:8)
- [ ] `CloudAuth.account(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/CloudAuth.java:8)
- [ ] `CloudAuth.expires(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/CloudAuth.java:8)

### `CloudSync`

- [ ] `CloudSync.lastSync`: it uses `Instant` (java.time) (com/wildfire/client/cloud/CloudSync.java:59)
- [ ] `CloudSync.fetchErrors`: it uses `Instant` (java.time) (com/wildfire/client/cloud/CloudSync.java:60)
- [ ] `CloudSync.disableFetchingUntil`: it uses `Instant` (java.time) (com/wildfire/client/cloud/CloudSync.java:61)
- [ ] `CloudSync.auth`: it uses CloudAuth, which isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/CloudSync.java:62)
- [ ] `CloudSync.AUTH_LOCK`: it uses `Object` (com/wildfire/client/cloud/CloudSync.java:63)
- [ ] `CloudSync.SYNC_LOCK`: it uses `Object` (com/wildfire/client/cloud/CloudSync.java:64)
- [ ] `CloudSync.EXECUTOR`: it calls Minecraft's `Util`.ioPool (com/wildfire/client/cloud/CloudSync.java:65)
- [ ] `CloudSync.GSON`: Gson.registerTypeAdapter (com/wildfire/client/cloud/CloudSync.java:66)
- [ ] `CloudSync.CLIENT`: a lambda (com/wildfire/client/cloud/CloudSync.java:67)
- [ ] `CloudSync.USER_AGENT`: it creates `StringJoiner` (java.util) (com/wildfire/client/cloud/CloudSync.java:76)
- [ ] `CloudSync.QUEUED`: it uses `Queue` (java.util) (com/wildfire/client/cloud/CloudSync.java:81)
- [ ] `CloudSync.FETCH_CACHE`: it uses `Cache` (com.google.common.cache) (com/wildfire/client/cloud/CloudSync.java:82)
- [x] `CloudSync.DEFAULT_CLOUD_URL` (com/wildfire/client/cloud/CloudSync.java:86)
- [x] `CloudSync.SYNC_COOLDOWN` (com/wildfire/client/cloud/CloudSync.java:87)
- [x] `CloudSync.CloudSync(0)` (com/wildfire/client/cloud/CloudSync.java:89)
- [ ] `CloudSync.syncOnCooldown(0)`: it uses CloudSync.lastSync, which isn't translated (it uses `Instant` (java.time)) (com/wildfire/client/cloud/CloudSync.java:93)
- [ ] `CloudSync.unavailableReason(0)`: it uses SyncUnavailable, which isn't translated (its constants carry values) (com/wildfire/client/cloud/CloudSync.java:97)
- [ ] `CloudSync.isAvailable(0)`: it calls CloudSync.unavailableReason, which isn't translated (com/wildfire/client/cloud/CloudSync.java:115)
- [ ] `CloudSync.isEnabled(0)`: it calls CloudSync.isAvailable, which isn't translated (com/wildfire/client/cloud/CloudSync.java:119)
- [ ] `CloudSync.getCloudServer(0)`: it calls ClientConfig.config, which isn't translated (com/wildfire/client/cloud/CloudSync.java:123)
- [ ] `CloudSync.markFetchError(0)`: it uses CloudSync.fetchErrors, which isn't translated (it uses `Instant` (java.time)) (com/wildfire/client/cloud/CloudSync.java:128)
- [ ] `CloudSync.isFetchingDisabled(1)`: it calls CloudSync.isAvailable, which isn't translated (com/wildfire/client/cloud/CloudSync.java:137)
- [ ] `CloudSync.createRequest(1)`: it uses `Builder` (java.net.http.HttpClient) (com/wildfire/client/cloud/CloudSync.java:145)
- [ ] `CloudSync.generateServerId(0)`: it uses `BigInteger` (java.math) (com/wildfire/client/cloud/CloudSync.java:150)
- [ ] `CloudSync.getAuthToken(0)`: it calls SyncLog.add, which isn't translated (com/wildfire/client/cloud/CloudSync.java:156)
- [ ] `CloudSync.sync(1)`: it uses `Void` (com/wildfire/client/cloud/CloudSync.java:210)
- [ ] `CloudSync.syncInternal(2)`: it uses `Void` (com/wildfire/client/cloud/CloudSync.java:228)
- [ ] `CloudSync.deleteProfile(1)`: it uses `Void` (com/wildfire/client/cloud/CloudSync.java:260)
- [ ] `CloudSync.getProfile(1)`: it uses `UUID` (java.util) (com/wildfire/client/cloud/CloudSync.java:280)
- [ ] `CloudSync.getProfile(2)`: it uses `UUID` (java.util) (com/wildfire/client/cloud/CloudSync.java:284)
- [ ] `CloudSync.getMultiple(1)`: it uses `UUID` (java.util) (com/wildfire/client/cloud/CloudSync.java:314)
- [ ] `CloudSync.queueFetch(1)`: it uses `UUID` (java.util) (com/wildfire/client/cloud/CloudSync.java:341)
- [ ] `CloudSync.sendNextQueueBatch(0)`: it uses CloudSync.QUEUED, which isn't translated (it uses `Queue` (java.util)) (com/wildfire/client/cloud/CloudSync.java:360)

### `CloudUtils`

- [x] `CloudUtils.CloudUtils(0)` (com/wildfire/client/cloud/CloudUtils.java:8)
- [ ] `CloudUtils.checkForSessionTampering(0)`: it uses Minecraft's `SessionService` (com/wildfire/client/cloud/CloudUtils.java:12)

### `QueuedFetch`: it uses `UUID` (java.util)

- [ ] `QueuedFetch.QueuedFetch(2)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/QueuedFetch.java:8)
- [ ] `QueuedFetch.uuid(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/QueuedFetch.java:8)
- [ ] `QueuedFetch.future(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/cloud/QueuedFetch.java:8)

### `SyncingTooFrequentlyException`: it extends `RuntimeException`


### `SyncLog`

- [ ] `SyncLog.SYNC_LOG`: it uses Entry, which isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/cloud/SyncLog.java:13)
- [ ] `SyncLog.verbosity(0)`: it uses SyncVerbosity, which isn't translated (its constants carry values) (com/wildfire/client/cloud/SyncLog.java:15)
- [ ] `SyncLog.add(2)`: it uses WildfireLang, which isn't translated (its constants carry values) (com/wildfire/client/cloud/SyncLog.java:19)
- [ ] `SyncLog.add(1)`: it uses WildfireLang, which isn't translated (its constants carry values) (com/wildfire/client/cloud/SyncLog.java:25)

### `SyncLog.Entry`: it uses Minecraft's `Component`

- [x] `SyncLog.Entry.NEW_COLOR` (com/wildfire/client/cloud/SyncLog.java:33)
- [x] `SyncLog.Entry.OLD_COLOR` (com/wildfire/client/cloud/SyncLog.java:34)
- [ ] `SyncLog.Entry.Entry(2)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/cloud/SyncLog.java:32)
- [ ] `SyncLog.Entry.color(0)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/cloud/SyncLog.java:36)
- [ ] `SyncLog.Entry.text(0)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/cloud/SyncLog.java:32)
- [ ] `SyncLog.Entry.timestamp(0)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/cloud/SyncLog.java:32)

### `SyncUnavailable`: its constants carry values

- [ ] `SyncUnavailable.SyncUnavailable(1)`: its class isn't translated (its constants carry values) (com/wildfire/client/cloud/SyncUnavailable.java:12)
- [ ] `SyncUnavailable.text(0)`: its class isn't translated (its constants carry values) (com/wildfire/client/cloud/SyncUnavailable.java:16)

### `ClientCommandHelper`: it's an interface

- [ ] `ClientCommandHelper.getLevel(1)`: it has no body (com/wildfire/client/command/ClientCommandHelper.java:9)
- [ ] `ClientCommandHelper.getPlayer(1)`: it has no body (com/wildfire/client/command/ClientCommandHelper.java:11)
- [ ] `ClientCommandHelper.getMinecraft(1)`: it has no body (com/wildfire/client/command/ClientCommandHelper.java:13)

### `WildfireClientCommand`: it's generic

- [ ] `WildfireClientCommand.WildfireClientCommand(1)`: its class isn't translated (it's generic) (com/wildfire/client/command/WildfireClientCommand.java:33)
- [ ] `WildfireClientCommand.register(1)`: its class isn't translated (it's generic) (com/wildfire/client/command/WildfireClientCommand.java:37)
- [ ] `WildfireClientCommand.openConfig(1)`: its class isn't translated (it's generic) (com/wildfire/client/command/WildfireClientCommand.java:73)
- [ ] `WildfireClientCommand.openFirstTime(1)`: its class isn't translated (it's generic) (com/wildfire/client/command/WildfireClientCommand.java:82)
- [ ] `WildfireClientCommand.getEntityLookingAt(1)`: its class isn't translated (it's generic) (com/wildfire/client/command/WildfireClientCommand.java:93)
- [ ] `WildfireClientCommand.setLogLevel(1)`: its class isn't translated (it's generic) (com/wildfire/client/command/WildfireClientCommand.java:109)
- [ ] `WildfireClientCommand.getUsers(1)`: its class isn't translated (it's generic) (com/wildfire/client/command/WildfireClientCommand.java:120)
- [ ] `WildfireClientCommand.dump(3)`: it's generic (com/wildfire/client/command/WildfireClientCommand.java:147)
- [ ] `WildfireClientCommand.invalidateCache(1)`: its class isn't translated (it's generic) (com/wildfire/client/command/WildfireClientCommand.java:167)

### `ClientConfig`: it's an interface

- [ ] `ClientConfig.config(0)`: an instance field used from a static method (com/wildfire/client/config/ClientConfig.java:10)
- [ ] `ClientConfig.current(0)`: it has no body (com/wildfire/client/config/ClientConfig.java:14)
- [ ] `ClientConfig.load(1)`: it has no body (com/wildfire/client/config/ClientConfig.java:16)
- [ ] `ClientConfig.save(0)`: it has no body (com/wildfire/client/config/ClientConfig.java:18)
- [ ] `ClientConfig.displayOwnNameTag(0)`: it has no body (com/wildfire/client/config/ClientConfig.java:20)

### `ClientConfigInstance`: it uses ConfigValue, which isn't translated (it's an interface)

- [ ] `ClientConfigInstance.FIRST_TIME_LOAD`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/client/config/ClientConfigInstance.java:18)
- [ ] `ClientConfigInstance.SHOW_TOAST`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/client/config/ClientConfigInstance.java:19)
- [ ] `ClientConfigInstance.PLAYER_LIST_MODE`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/client/config/ClientConfigInstance.java:20)
- [ ] `ClientConfigInstance.ARMOR_STAT`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/client/config/ClientConfigInstance.java:23)
- [ ] `ClientConfigInstance.HIDE_OWN_CONTRIBUTOR_TAG`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/client/config/ClientConfigInstance.java:24)
- [ ] `ClientConfigInstance.CODEC`: it uses Minecraft's `Codec` (com/wildfire/client/config/ClientConfigInstance.java:25)
- [ ] `ClientConfigInstance.ClientConfigInstance(7)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/ClientConfigInstance.java:38)
- [ ] `ClientConfigInstance.firstTimeLoad(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/ClientConfigInstance.java:9)
- [ ] `ClientConfigInstance.showToast(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/ClientConfigInstance.java:9)
- [ ] `ClientConfigInstance.armorStat(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/ClientConfigInstance.java:9)
- [ ] `ClientConfigInstance.playerListMode(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/ClientConfigInstance.java:9)
- [ ] `ClientConfigInstance.hideOwnContributorTag(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/ClientConfigInstance.java:9)
- [ ] `ClientConfigInstance.cloudSync(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/ClientConfigInstance.java:9)
- [ ] `ClientConfigInstance.overrides(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/ClientConfigInstance.java:9)

### `CloudSyncConfig`: it uses ConfigValue, which isn't translated (it's an interface)

- [ ] `CloudSyncConfig.CLOUD_SYNC_ENABLED`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/client/config/CloudSyncConfig.java:12)
- [ ] `CloudSyncConfig.AUTOMATIC_CLOUD_SYNC`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/client/config/CloudSyncConfig.java:13)
- [ ] `CloudSyncConfig.CLOUD_SERVER`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/client/config/CloudSyncConfig.java:14)
- [ ] `CloudSyncConfig.SYNC_VERBOSITY`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/client/config/CloudSyncConfig.java:15)
- [ ] `CloudSyncConfig.CODEC`: it uses Minecraft's `MapCodec` (com/wildfire/client/config/CloudSyncConfig.java:18)
- [ ] `CloudSyncConfig.CloudSyncConfig(4)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/CloudSyncConfig.java:28)
- [ ] `CloudSyncConfig.enabled(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/CloudSyncConfig.java:11)
- [ ] `CloudSyncConfig.automatic(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/CloudSyncConfig.java:11)
- [ ] `CloudSyncConfig.server(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/CloudSyncConfig.java:11)
- [ ] `CloudSyncConfig.logVerbosity(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/CloudSyncConfig.java:11)

### `ConfigOverrides`: it uses ConfigValue, which isn't translated (it's an interface)

- [ ] `ConfigOverrides.ARMOR_PHYSICS_OVERRIDE`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/client/config/ConfigOverrides.java:9)
- [ ] `ConfigOverrides.DISABLE_RENDERING`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/client/config/ConfigOverrides.java:10)
- [ ] `ConfigOverrides.DISABLE_SOUND_REPLACEMENT`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/client/config/ConfigOverrides.java:11)
- [ ] `ConfigOverrides.CODEC`: it uses Minecraft's `MapCodec` (com/wildfire/client/config/ConfigOverrides.java:12)
- [ ] `ConfigOverrides.ConfigOverrides(3)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/ConfigOverrides.java:21)
- [ ] `ConfigOverrides.armorPhysics(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/ConfigOverrides.java:8)
- [ ] `ConfigOverrides.disableRendering(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/ConfigOverrides.java:8)
- [ ] `ConfigOverrides.disableSoundReplacement(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/client/config/ConfigOverrides.java:8)

### `JsonClientConfig`: it implements `ClientConfig`

- [ ] `JsonClientConfig.JsonClientConfig(0)`: its class isn't translated (it implements `ClientConfig`) (com/wildfire/client/config/JsonClientConfig.java:12)
- [ ] `JsonClientConfig.current(0)`: its class isn't translated (it implements `ClientConfig`) (com/wildfire/client/config/JsonClientConfig.java:18)
- [ ] `JsonClientConfig.load(1)`: its class isn't translated (it implements `ClientConfig`) (com/wildfire/client/config/JsonClientConfig.java:23)
- [ ] `JsonClientConfig.save(0)`: its class isn't translated (it implements `ClientConfig`) (com/wildfire/client/config/JsonClientConfig.java:28)
- [ ] `JsonClientConfig.displayOwnNameTag(0)`: its class isn't translated (it implements `ClientConfig`) (com/wildfire/client/config/JsonClientConfig.java:33)

### `Contributor`: it uses Role, which isn't translated (its constants carry values)

- [ ] `Contributor.DEFAULT_COLOR`: it uses Minecraft's `TextColor` (com/wildfire/client/contributors/Contributor.java:11)
- [ ] `Contributor.Contributor(3)`: its class isn't translated (it uses Role, which isn't translated (its constants carry values)) (com/wildfire/client/contributors/Contributor.java:10)
- [ ] `Contributor.getColor(0)`: its class isn't translated (it uses Role, which isn't translated (its constants carry values)) (com/wildfire/client/contributors/Contributor.java:13)
- [ ] `Contributor.asText(0)`: its class isn't translated (it uses Role, which isn't translated (its constants carry values)) (com/wildfire/client/contributors/Contributor.java:17)
- [ ] `Contributor.name(0)`: its class isn't translated (it uses Role, which isn't translated (its constants carry values)) (com/wildfire/client/contributors/Contributor.java:10)
- [ ] `Contributor.role(0)`: its class isn't translated (it uses Role, which isn't translated (its constants carry values)) (com/wildfire/client/contributors/Contributor.java:10)
- [ ] `Contributor.showInCredits(0)`: its class isn't translated (it uses Role, which isn't translated (its constants carry values)) (com/wildfire/client/contributors/Contributor.java:10)

### `Contributor.Role`: its constants carry values

- [ ] `Contributor.Role.Role(2)`: its class isn't translated (its constants carry values) (com/wildfire/client/contributors/Contributor.java:35)
- [ ] `Contributor.Role.Role(2)`: its class isn't translated (its constants carry values) (com/wildfire/client/contributors/Contributor.java:39)
- [ ] `Contributor.Role.Role(1)`: its class isn't translated (its constants carry values) (com/wildfire/client/contributors/Contributor.java:44)
- [ ] `Contributor.Role.getColor(0)`: its class isn't translated (its constants carry values) (com/wildfire/client/contributors/Contributor.java:48)
- [ ] `Contributor.Role.withColor(1)`: its class isn't translated (its constants carry values) (com/wildfire/client/contributors/Contributor.java:52)
- [ ] `Contributor.Role.shortName(0)`: its class isn't translated (its constants carry values) (com/wildfire/client/contributors/Contributor.java:57)

### `Contributors`

- [ ] `Contributors.CREATOR_UUID`: it uses `UUID` (java.util) (com/wildfire/client/contributors/Contributors.java:17)
- [ ] `Contributors.CONTRIBUTORS`: it uses `UUID` (java.util) (com/wildfire/client/contributors/Contributors.java:18)
- [x] `Contributors.Contributors(0)` (com/wildfire/client/contributors/Contributors.java:20)
- [ ] `Contributors.getContributors(0)`: it uses `UUID` (java.util) (com/wildfire/client/contributors/Contributors.java:24)
- [ ] `Contributors.getContributorUUIDs(0)`: it uses `UUID` (java.util) (com/wildfire/client/contributors/Contributors.java:28)
- [ ] `Contributors.map(2)`: it's generic (com/wildfire/client/contributors/Contributors.java:32)
- [ ] `Contributors.getRole(1)`: it uses Role, which isn't translated (its constants carry values) (com/wildfire/client/contributors/Contributors.java:36)
- [ ] `Contributors.getNametag(1)`: it uses `UUID` (java.util) (com/wildfire/client/contributors/Contributors.java:40)
- [ ] `Contributors.getColor(1)`: it uses Minecraft's `TextColor` (com/wildfire/client/contributors/Contributors.java:44)
- [ ] `Contributors.addContributor(4)`: it uses Role, which isn't translated (its constants carry values) (com/wildfire/client/contributors/Contributors.java:48)
- [ ] `Contributors.addContributor(3)`: it uses Role, which isn't translated (its constants carry values) (com/wildfire/client/contributors/Contributors.java:54)

### `UUIDPattern`: it's an annotation


### `FakeGUIPlayer`: it uses `UUID` (java.util)

- [ ] `FakeGUIPlayer.FEMALE_CHANGES`: it uses `AvatarConfig` (com.wildfire.common.entities.avatars) (com/wildfire/client/gui/FakeGUIPlayer.java:31)
- [ ] `FakeGUIPlayer.FakeGUIPlayer(4)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/gui/FakeGUIPlayer.java:42)
- [ ] `FakeGUIPlayer.FakeGUIPlayer(3)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/gui/FakeGUIPlayer.java:49)
- [ ] `FakeGUIPlayer.getEntity(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/gui/FakeGUIPlayer.java:53)
- [ ] `FakeGUIPlayer.getUUID(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/gui/FakeGUIPlayer.java:57)
- [ ] `FakeGUIPlayer.getName(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/gui/FakeGUIPlayer.java:61)
- [ ] `FakeGUIPlayer.getRole(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/gui/FakeGUIPlayer.java:65)
- [ ] `FakeGUIPlayer.getRoleOrGeneric(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/gui/FakeGUIPlayer.java:69)
- [ ] `FakeGUIPlayer.getDescription(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/gui/FakeGUIPlayer.java:74)
- [ ] `FakeGUIPlayer.tick(0)`: its class isn't translated (it uses `UUID` (java.util)) (com/wildfire/client/gui/FakeGUIPlayer.java:78)
- [ ] `FakeGUIPlayer.createPlayerSupplier(3)`: its body couldn't be read: an assert (com/wildfire/client/gui/FakeGUIPlayer.java:86)
- [ ] `FakeGUIPlayer.loadFromCloud(3)`: it uses `UUID` (java.util) (com/wildfire/client/gui/FakeGUIPlayer.java:109)

### `FakeGUIPlayer.GUIMannequin`: it extends Minecraft's `ClientMannequin`

- [ ] `FakeGUIPlayer.GUIMannequin.GUIMannequin(3)`: its class isn't translated (it extends Minecraft's `ClientMannequin`) (com/wildfire/client/gui/FakeGUIPlayer.java:128)
- [ ] `FakeGUIPlayer.GUIMannequin.applyLoadedSkin(0)`: its class isn't translated (it extends Minecraft's `ClientMannequin`) (com/wildfire/client/gui/FakeGUIPlayer.java:135)
- [ ] `FakeGUIPlayer.GUIMannequin.getProfile(0)`: its class isn't translated (it extends Minecraft's `ClientMannequin`) (com/wildfire/client/gui/FakeGUIPlayer.java:145)

### `IFancyFontRenderer`: it's an interface

- [ ] `IFancyFontRenderer.font(0)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/IFancyFontRenderer.java:14)
- [ ] `IFancyFontRenderer.getTimeOpened(0)`: it has no body (com/wildfire/client/gui/IFancyFontRenderer.java:18)
- [ ] `IFancyFontRenderer.drawScrollingString(9)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/IFancyFontRenderer.java:20)
- [ ] `IFancyFontRenderer.drawScrollingString(10)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/IFancyFontRenderer.java:34)
- [ ] `IFancyFontRenderer.drawScrollingString(10)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/IFancyFontRenderer.java:49)
- [ ] `IFancyFontRenderer.drawScrollingString(11)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/IFancyFontRenderer.java:64)
- [ ] `IFancyFontRenderer.drawScrollingString(9)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/IFancyFontRenderer.java:80)
- [ ] `IFancyFontRenderer.drawScrollingString(10)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/IFancyFontRenderer.java:94)
- [ ] `IFancyFontRenderer.drawScaledScrollingString(10)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/IFancyFontRenderer.java:130)
- [ ] `IFancyFontRenderer.drawScaledScrollingString(11)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/IFancyFontRenderer.java:145)
- [ ] `IFancyFontRenderer.drawScaledScrollingString(10)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/IFancyFontRenderer.java:161)
- [ ] `IFancyFontRenderer.drawScaledScrollingString(11)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/IFancyFontRenderer.java:176)
- [ ] `IFancyFontRenderer.prepScrollingString(9)`: it calls Minecraft's GuiGraphics.enableScissor (no Horizon helper for it yet) (com/wildfire/client/gui/IFancyFontRenderer.java:215)
- [ ] `IFancyFontRenderer.getOverflowedBy(3)`: it calls Minecraft's Font.isBidirectional (no Horizon helper for it yet) (com/wildfire/client/gui/IFancyFontRenderer.java:222)
- [ ] `IFancyFontRenderer.prepTextScale(5)`: it uses `Matrix3x2fStack` (org.joml) (com/wildfire/client/gui/IFancyFontRenderer.java:234)
- [ ] `IFancyFontRenderer.drawCenteredTextWrapped(6)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/IFancyFontRenderer.java:244)

### `IFancyFontRenderer.TextAlignment`

- [ ] `IFancyFontRenderer.TextAlignment.getTarget(4)`: it uses Minecraft's `Font` (com/wildfire/client/gui/IFancyFontRenderer.java:260)

### `BaseWildfireScreen`: it extends Minecraft's `Screen`

- [x] `BaseWildfireScreen.ENTITY_SCALE` (com/wildfire/client/gui/screen/BaseWildfireScreen.java:28)
- [ ] `BaseWildfireScreen.BaseWildfireScreen(3)`: its class isn't translated (it extends Minecraft's `Screen`) (com/wildfire/client/gui/screen/BaseWildfireScreen.java:33)
- [ ] `BaseWildfireScreen.addButton(1)`: its class isn't translated (it extends Minecraft's `Screen`) (com/wildfire/client/gui/screen/BaseWildfireScreen.java:39)
- [ ] `BaseWildfireScreen.addSlider(1)`: its class isn't translated (it extends Minecraft's `Screen`) (com/wildfire/client/gui/screen/BaseWildfireScreen.java:45)
- [ ] `BaseWildfireScreen.getEntity(0)`: its class isn't translated (it extends Minecraft's `Screen`) (com/wildfire/client/gui/screen/BaseWildfireScreen.java:52)
- [ ] `BaseWildfireScreen.save(0)`: its class isn't translated (it extends Minecraft's `Screen`) (com/wildfire/client/gui/screen/BaseWildfireScreen.java:61)
- [ ] `BaseWildfireScreen.init(0)`: its class isn't translated (it extends Minecraft's `Screen`) (com/wildfire/client/gui/screen/BaseWildfireScreen.java:75)
- [ ] `BaseWildfireScreen.getTimeOpened(0)`: its class isn't translated (it extends Minecraft's `Screen`) (com/wildfire/client/gui/screen/BaseWildfireScreen.java:80)
- [ ] `BaseWildfireScreen.isPauseScreen(0)`: its class isn't translated (it extends Minecraft's `Screen`) (com/wildfire/client/gui/screen/BaseWildfireScreen.java:85)
- [ ] `BaseWildfireScreen.onClose(0)`: its class isn't translated (it extends Minecraft's `Screen`) (com/wildfire/client/gui/screen/BaseWildfireScreen.java:89)
- [ ] `BaseWildfireScreen.renderPlayerInFrame(5)`: its class isn't translated (it extends Minecraft's `Screen`) (com/wildfire/client/gui/screen/BaseWildfireScreen.java:93)
- [ ] `BaseWildfireScreen.getEntityScale(2)`: it uses Minecraft's `LivingEntity` (com/wildfire/client/gui/screen/BaseWildfireScreen.java:102)
- [ ] `BaseWildfireScreen.getEntityScale(3)`: it uses Minecraft's `LivingEntity` (com/wildfire/client/gui/screen/BaseWildfireScreen.java:106)
- [ ] `BaseWildfireScreen.guiTextured(0)`: it uses Minecraft's `RenderPipeline` (com/wildfire/client/gui/screen/BaseWildfireScreen.java:120)

### `WardrobeBrowserScreen`: it extends `BaseWildfireScreen`

- [x] `WardrobeBrowserScreen.BACKGROUND_MALE` (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:45)
- [x] `WardrobeBrowserScreen.BACKGROUND_FEMALE` (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:46)
- [x] `WardrobeBrowserScreen.BACKGROUND_OTHER` (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:47)
- [x] `WardrobeBrowserScreen.TXTR_RIBBON` (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:48)
- [x] `WardrobeBrowserScreen.CLOUD_ICON` (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:49)
- [ ] `WardrobeBrowserScreen.isBreastCancerAwarenessMonth`: it calls `ZonedDateTime` (java.time).now (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:50)
- [ ] `WardrobeBrowserScreen.WardrobeBrowserScreen(2)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:53)
- [ ] `WardrobeBrowserScreen.create(2)`: it uses BaseWildfireScreen, which isn't translated (it extends Minecraft's `Screen`) (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:57)
- [ ] `WardrobeBrowserScreen.open(2)`: it's overloaded with the same number of parameters (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:64)
- [ ] `WardrobeBrowserScreen.open(2)`: it's overloaded with the same number of parameters (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:68)
- [ ] `WardrobeBrowserScreen.init(0)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:72)
- [ ] `WardrobeBrowserScreen.extractBackground(4)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:135)
- [ ] `WardrobeBrowserScreen.extractRenderState(4)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:147)
- [ ] `WardrobeBrowserScreen.drawCreatorContributorText(4)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java:173)

### `WildfireBreastCustomizationScreen`: it extends `BaseWildfireScreen`

- [x] `WildfireBreastCustomizationScreen.FULL_WIDTH` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:28)
- [x] `WildfireBreastCustomizationScreen.HALF_WIDTH` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:29)
- [ ] `WildfireBreastCustomizationScreen.ENABLED`: it uses Minecraft's `Component` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:30)
- [ ] `WildfireBreastCustomizationScreen.DISABLED`: it uses Minecraft's `Component` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:31)
- [x] `WildfireBreastCustomizationScreen.BACKGROUND_FEMALE` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:32)
- [x] `WildfireBreastCustomizationScreen.BACKGROUND_OTHER` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:33)
- [x] `WildfireBreastCustomizationScreen.BACKGROUND_CUSTOMIZATION` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:34)
- [x] `WildfireBreastCustomizationScreen.BACKGROUND_PHYSICS` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:35)
- [x] `WildfireBreastCustomizationScreen.BACKGROUND_MISC` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:36)
- [ ] `WildfireBreastCustomizationScreen.WildfireBreastCustomizationScreen(2)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:39)
- [ ] `WildfireBreastCustomizationScreen.init(0)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:43)
- [ ] `WildfireBreastCustomizationScreen.removed(0)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:84)
- [ ] `WildfireBreastCustomizationScreen.disableJump(0)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:88)
- [ ] `WildfireBreastCustomizationScreen.initCustomizationTab(1)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:98)
- [ ] `WildfireBreastCustomizationScreen.initPhysicsTab(1)`: its body couldn't be read: `var` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:145)
- [ ] `WildfireBreastCustomizationScreen.initMiscTab(1)`: its body couldn't be read: `var` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:235)
- [ ] `WildfireBreastCustomizationScreen.extractBackground(4)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:290)
- [ ] `WildfireBreastCustomizationScreen.mouseReleased(1)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:309)

### `WildfireBreastCustomizationScreen.Tab`: its constants carry values

- [ ] `WildfireBreastCustomizationScreen.Tab.Tab(2)`: its class isn't translated (its constants carry values) (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java:326)

### `WildfireBreastUVEditorScreen`: it extends `BaseWildfireScreen`

- [x] `WildfireBreastUVEditorScreen.TEXTURE_ADD` (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:34)
- [x] `WildfireBreastUVEditorScreen.TEXTURE_SUBTRACT` (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:35)
- [x] `WildfireBreastUVEditorScreen.sidebarWidth` (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:41)
- [x] `WildfireBreastUVEditorScreen.textureDrawWidth` (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:42)
- [x] `WildfireBreastUVEditorScreen.textureSourceWidth` (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:43)
- [x] `WildfireBreastUVEditorScreen.uvWindowScaleFactor` (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:44)
- [ ] `WildfireBreastUVEditorScreen.WildfireBreastUVEditorScreen(2)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:46)
- [ ] `WildfireBreastUVEditorScreen.init(0)`: its body couldn't be read: an assert (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:50)
- [ ] `WildfireBreastUVEditorScreen.selectBreastUVMap(1)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:148)
- [ ] `WildfireBreastUVEditorScreen.extractBackground(4)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:154)
- [ ] `WildfireBreastUVEditorScreen.tick(0)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:164)
- [ ] `WildfireBreastUVEditorScreen.extractRenderState(4)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:175)
- [ ] `WildfireBreastUVEditorScreen.drawFaceBorders(5)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:287)
- [ ] `WildfireBreastUVEditorScreen.mouseClicked(2)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:330)
- [ ] `WildfireBreastUVEditorScreen.getPositionIncrement(0)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java:364)

### `WildfireCloudSyncScreen`: it extends `BaseWildfireScreen`

- [x] `WildfireCloudSyncScreen.BACKGROUND` (com/wildfire/client/gui/screen/WildfireCloudSyncScreen.java:25)
- [ ] `WildfireCloudSyncScreen.ENABLED`: it uses Minecraft's `Component` (com/wildfire/client/gui/screen/WildfireCloudSyncScreen.java:26)
- [ ] `WildfireCloudSyncScreen.DISABLED`: it uses Minecraft's `Component` (com/wildfire/client/gui/screen/WildfireCloudSyncScreen.java:27)
- [ ] `WildfireCloudSyncScreen.WildfireCloudSyncScreen(2)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireCloudSyncScreen.java:29)
- [ ] `WildfireCloudSyncScreen.init(0)`: its body couldn't be read: `var` (com/wildfire/client/gui/screen/WildfireCloudSyncScreen.java:33)
- [ ] `WildfireCloudSyncScreen.sync(1)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireCloudSyncScreen.java:98)
- [ ] `WildfireCloudSyncScreen.delete(1)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireCloudSyncScreen.java:120)
- [ ] `WildfireCloudSyncScreen.extractBackground(4)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireCloudSyncScreen.java:134)
- [ ] `WildfireCloudSyncScreen.extractRenderState(4)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireCloudSyncScreen.java:140)
- [ ] `WildfireCloudSyncScreen.removed(0)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireCloudSyncScreen.java:162)

### `WildfireCreditsScreen`: it extends `BaseWildfireScreen`

- [x] `WildfireCreditsScreen.CREDIT_CONTAINER` (com/wildfire/client/gui/screen/WildfireCreditsScreen.java:26)
- [x] `WildfireCreditsScreen.CREDIT_OUTLINE` (com/wildfire/client/gui/screen/WildfireCreditsScreen.java:27)
- [x] `WildfireCreditsScreen.BUTTON_CONTAINER` (com/wildfire/client/gui/screen/WildfireCreditsScreen.java:28)
- [x] `WildfireCreditsScreen.TAB_CONTAINER` (com/wildfire/client/gui/screen/WildfireCreditsScreen.java:29)
- [x] `WildfireCreditsScreen.boxesPerPage` (com/wildfire/client/gui/screen/WildfireCreditsScreen.java:48)
- [ ] `WildfireCreditsScreen.WildfireCreditsScreen(2)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireCreditsScreen.java:53)
- [ ] `WildfireCreditsScreen.init(0)`: its body couldn't be read: `var` (com/wildfire/client/gui/screen/WildfireCreditsScreen.java:57)
- [ ] `WildfireCreditsScreen.extractBackground(4)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireCreditsScreen.java:131)
- [ ] `WildfireCreditsScreen.tick(0)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireCreditsScreen.java:135)
- [ ] `WildfireCreditsScreen.getTotalPages(0)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireCreditsScreen.java:143)
- [ ] `WildfireCreditsScreen.getActiveBoxes(0)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireCreditsScreen.java:147)
- [ ] `WildfireCreditsScreen.extractRenderState(4)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireCreditsScreen.java:151)

### `WildfireCreditsScreen.Category`


### `WildfireFirstTimeSetupScreen`: it extends `BaseWildfireScreen`

- [ ] `WildfireFirstTimeSetupScreen.DESCRIPTION`: it uses Minecraft's `Component` (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:33)
- [ ] `WildfireFirstTimeSetupScreen.NOTICE`: it uses Minecraft's `Component` (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:34)
- [x] `WildfireFirstTimeSetupScreen.SCREEN_WIDTH` (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:35)
- [ ] `WildfireFirstTimeSetupScreen.ENABLE_CLOUD_SYNCING`: it uses Minecraft's `Component` (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:36)
- [ ] `WildfireFirstTimeSetupScreen.DISABLE_CLOUD_SYNCING`: it uses Minecraft's `Component` (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:37)
- [x] `WildfireFirstTimeSetupScreen.BACKGROUND` (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:38)
- [ ] `WildfireFirstTimeSetupScreen.keiraUUID`: it uses `UUID` (java.util) (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:39)
- [ ] `WildfireFirstTimeSetupScreen.WildfireFirstTimeSetupScreen(2)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:42)
- [ ] `WildfireFirstTimeSetupScreen.init(0)`: its body couldn't be read: `var` (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:46)
- [ ] `WildfireFirstTimeSetupScreen.doInitialSync(0)`: its body couldn't be read: an assert (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:76)
- [ ] `WildfireFirstTimeSetupScreen.extractBackground(4)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:100)
- [ ] `WildfireFirstTimeSetupScreen.tick(0)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:105)
- [ ] `WildfireFirstTimeSetupScreen.extractRenderState(4)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:110)
- [ ] `WildfireFirstTimeSetupScreen.removed(0)`: its class isn't translated (it extends `BaseWildfireScreen`) (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java:126)

### `SyncedPlayerList`

- [x] `SyncedPlayerList.ticks` (com/wildfire/client/gui/SyncedPlayerList.java:33)
- [ ] `SyncedPlayerList.syncedPlayers`: it uses SyncedPlayer, which isn't translated (it uses Minecraft's `TextColor`) (com/wildfire/client/gui/SyncedPlayerList.java:34)
- [x] `SyncedPlayerList.TIME_STARTED` (com/wildfire/client/gui/SyncedPlayerList.java:35)
- [ ] `SyncedPlayerList.FALLBACK_FONT_RENDERER`: it uses IFancyFontRenderer, which isn't translated (it's an interface) (com/wildfire/client/gui/SyncedPlayerList.java:36)
- [x] `SyncedPlayerList.SyncedPlayerList(0)` (com/wildfire/client/gui/SyncedPlayerList.java:38)
- [x] `SyncedPlayerList.resetTimer(0)` (com/wildfire/client/gui/SyncedPlayerList.java:42)
- [ ] `SyncedPlayerList.drawSyncedPlayers(1)`: it calls Minecraft's GuiGraphics.guiWidth (no Horizon helper for it yet) (com/wildfire/client/gui/SyncedPlayerList.java:46)
- [ ] `SyncedPlayerList.drawSyncedPlayers(4)`: it uses IFancyFontRenderer, which isn't translated (it's an interface) (com/wildfire/client/gui/SyncedPlayerList.java:63)
- [ ] `SyncedPlayerList.onTick(1)`: `++` inside an expression (com/wildfire/client/gui/SyncedPlayerList.java:77)
- [ ] `SyncedPlayerList.getTabOverlayMaxLineWidth(1)`: it uses Minecraft's `PlayerTabOverlay` (com/wildfire/client/gui/SyncedPlayerList.java:103)

### `SyncedPlayerList.SyncedPlayer`: it uses Minecraft's `TextColor`

- [ ] `SyncedPlayerList.SyncedPlayer.SyncedPlayer(3)`: its class isn't translated (it uses Minecraft's `TextColor`) (com/wildfire/client/gui/SyncedPlayerList.java:169)
- [ ] `SyncedPlayerList.SyncedPlayer.coloredName(0)`: its class isn't translated (it uses Minecraft's `TextColor`) (com/wildfire/client/gui/SyncedPlayerList.java:170)
- [ ] `SyncedPlayerList.SyncedPlayer.name(0)`: its class isn't translated (it uses Minecraft's `TextColor`) (com/wildfire/client/gui/SyncedPlayerList.java:169)
- [ ] `SyncedPlayerList.SyncedPlayer.color(0)`: its class isn't translated (it uses Minecraft's `TextColor`) (com/wildfire/client/gui/SyncedPlayerList.java:169)
- [ ] `SyncedPlayerList.SyncedPlayer.gender(0)`: its class isn't translated (it uses Minecraft's `TextColor`) (com/wildfire/client/gui/SyncedPlayerList.java:169)

### `WildfireButton`: it extends Minecraft's `Button`

- [ ] `WildfireButton.WildfireButton(8)`: its class isn't translated (it extends Minecraft's `Button`) (com/wildfire/client/gui/WildfireButton.java:20)
- [ ] `WildfireButton.updateMessage(0)`: its class isn't translated (it extends Minecraft's `Button`) (com/wildfire/client/gui/WildfireButton.java:35)
- [ ] `WildfireButton.getBackgroundColor(0)`: its class isn't translated (it extends Minecraft's `Button`) (com/wildfire/client/gui/WildfireButton.java:39)
- [ ] `WildfireButton.drawInner(4)`: its class isn't translated (it extends Minecraft's `Button`) (com/wildfire/client/gui/WildfireButton.java:47)
- [ ] `WildfireButton.extractContents(4)`: its class isn't translated (it extends Minecraft's `Button`) (com/wildfire/client/gui/WildfireButton.java:66)
- [ ] `WildfireButton.setTransparent(1)`: its class isn't translated (it extends Minecraft's `Button`) (com/wildfire/client/gui/WildfireButton.java:77)
- [ ] `WildfireButton.setActive(1)`: its class isn't translated (it extends Minecraft's `Button`) (com/wildfire/client/gui/WildfireButton.java:82)
- [ ] `WildfireButton.setVisible(1)`: its class isn't translated (it extends Minecraft's `Button`) (com/wildfire/client/gui/WildfireButton.java:87)
- [ ] `WildfireButton.getTimeOpened(0)`: its class isn't translated (it extends Minecraft's `Button`) (com/wildfire/client/gui/WildfireButton.java:96)

### `WildfireButton.Builder`: it uses Minecraft's `Component`

- [ ] `WildfireButton.Builder.message(1)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/gui/WildfireButton.java:113)
- [ ] `WildfireButton.Builder.position(2)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/gui/WildfireButton.java:118)
- [ ] `WildfireButton.Builder.size(2)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/gui/WildfireButton.java:124)
- [ ] `WildfireButton.Builder.onPress(1)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/gui/WildfireButton.java:130)
- [ ] `WildfireButton.Builder.narration(1)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/gui/WildfireButton.java:135)
- [ ] `WildfireButton.Builder.tooltip(1)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/gui/WildfireButton.java:140)
- [ ] `WildfireButton.Builder.active(1)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/gui/WildfireButton.java:145)
- [ ] `WildfireButton.Builder.active(1)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/gui/WildfireButton.java:149)
- [ ] `WildfireButton.Builder.renderer(1)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/gui/WildfireButton.java:154)
- [ ] `WildfireButton.Builder.build(1)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/gui/WildfireButton.java:159)

### `WildfireButton.ButtonRenderer`: it's an interface

- [ ] `WildfireButton.ButtonRenderer.render(5)`: it has no body (com/wildfire/client/gui/WildfireButton.java:175)

### `WildfireButton.PressAction`: it's an interface

- [ ] `WildfireButton.PressAction.onPress(1)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/WildfireButton.java:180)
- [ ] `WildfireButton.PressAction.onPress(1)`: its class isn't translated (it's an interface) (com/wildfire/client/gui/WildfireButton.java:184)

### `WildfireSlider`: it extends Minecraft's `AbstractWidget`

- [ ] `WildfireSlider.WildfireSlider(10)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:38)
- [ ] `WildfireSlider.setArrowKeyStep(1)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:59)
- [ ] `WildfireSlider.setMouseStep(1)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:63)
- [ ] `WildfireSlider.updateMessage(0)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:67)
- [ ] `WildfireSlider.applyValue(0)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:71)
- [ ] `WildfireSlider.save(0)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:80)
- [ ] `WildfireSlider.onRelease(1)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:87)
- [ ] `WildfireSlider.onClick(2)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:92)
- [ ] `WildfireSlider.keyPressed(1)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:97)
- [ ] `WildfireSlider.onDrag(3)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:110)
- [ ] `WildfireSlider.keyReleased(1)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:114)
- [ ] `WildfireSlider.createNarrationMessage(0)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:124)
- [ ] `WildfireSlider.extractWidgetRenderState(4)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:128)
- [ ] `WildfireSlider.getFloatValue(0)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:165)
- [ ] `WildfireSlider.getValue(0)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:169)
- [ ] `WildfireSlider.setValue(1)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:173)
- [ ] `WildfireSlider.setValueInternal(1)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:178)
- [ ] `WildfireSlider.updateWidgetNarration(1)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:184)
- [ ] `WildfireSlider.setValueFromMouse(1)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:195)
- [ ] `WildfireSlider.setVisible(1)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:207)
- [ ] `WildfireSlider.getTimeOpened(0)`: its class isn't translated (it extends Minecraft's `AbstractWidget`) (com/wildfire/client/gui/WildfireSlider.java:216)

### `WildfireSlider.Builder`: it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)

- [ ] `WildfireSlider.Builder.message(1)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:236)
- [ ] `WildfireSlider.Builder.position(2)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:241)
- [ ] `WildfireSlider.Builder.size(2)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:247)
- [ ] `WildfireSlider.Builder.update(1)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:253)
- [ ] `WildfireSlider.Builder.save(1)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:258)
- [ ] `WildfireSlider.Builder.range(1)`: its body couldn't be read: expected `)` but found `(` (line 264) (com/wildfire/client/gui/WildfireSlider.java:263)
- [ ] `WildfireSlider.Builder.range(2)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:275)
- [ ] `WildfireSlider.Builder.current(1)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:281)
- [ ] `WildfireSlider.Builder.forConfig(1)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:286)
- [ ] `WildfireSlider.Builder.active(1)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:291)
- [ ] `WildfireSlider.Builder.active(1)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:295)
- [ ] `WildfireSlider.Builder.step(1)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:300)
- [ ] `WildfireSlider.Builder.mouseStep(1)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:305)
- [ ] `WildfireSlider.Builder.build(1)`: its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)) (com/wildfire/client/gui/WildfireSlider.java:310)

### `WildfireToast`: it implements Minecraft's `Toast`

- [x] `WildfireToast.TEXTURE` (com/wildfire/client/gui/WildfireToast.java:22)
- [x] `WildfireToast.ICON` (com/wildfire/client/gui/WildfireToast.java:23)
- [ ] `WildfireToast.WildfireToast(3)`: its class isn't translated (it implements Minecraft's `Toast`) (com/wildfire/client/gui/WildfireToast.java:27)
- [ ] `WildfireToast.getWantedVisibility(0)`: its class isn't translated (it implements Minecraft's `Toast`) (com/wildfire/client/gui/WildfireToast.java:35)
- [ ] `WildfireToast.update(2)`: its class isn't translated (it implements Minecraft's `Toast`) (com/wildfire/client/gui/WildfireToast.java:39)
- [ ] `WildfireToast.height(0)`: its class isn't translated (it implements Minecraft's `Toast`) (com/wildfire/client/gui/WildfireToast.java:48)
- [ ] `WildfireToast.getTextHeight(0)`: its class isn't translated (it implements Minecraft's `Toast`) (com/wildfire/client/gui/WildfireToast.java:52)
- [ ] `WildfireToast.extractRenderState(3)`: its class isn't translated (it implements Minecraft's `Toast`) (com/wildfire/client/gui/WildfireToast.java:56)
- [ ] `WildfireToast.shouldHide(0)`: its class isn't translated (it implements Minecraft's `Toast`) (com/wildfire/client/gui/WildfireToast.java:69)
- [ ] `WildfireToast.hide(0)`: its class isn't translated (it implements Minecraft's `Toast`) (com/wildfire/client/gui/WildfireToast.java:74)
- [ ] `WildfireToast.getTimeOpened(0)`: its class isn't translated (it implements Minecraft's `Toast`) (com/wildfire/client/gui/WildfireToast.java:78)
- [ ] `LivingEntityMixin`: a Mixin class: its handlers are the injections, in the bundle's helpers (com/wildfire/client/gui/WildfireToast.java:16)

### `BothBreastsPhysics`: it uses BreastPhysics, which isn't translated (it uses Minecraft's `Pose`)

- [ ] `BothBreastsPhysics.BothBreastsPhysics(2)`: it stores a second reference to an object (Rust would need it copied or shared) (com/wildfire/client/physics/BothBreastsPhysics.java:9)
- [ ] `BothBreastsPhysics.BothBreastsPhysics(1)`: it uses EntityConfigHolder, which isn't translated (it's generic) (com/wildfire/client/physics/BothBreastsPhysics.java:10)
- [ ] `BothBreastsPhysics.tick(1)`: it uses Minecraft's `LivingEntity` (com/wildfire/client/physics/BothBreastsPhysics.java:14)
- [ ] `BothBreastsPhysics.left(0)`: its class isn't translated (it uses BreastPhysics, which isn't translated (it uses Minecraft's `Pose`)) (com/wildfire/client/physics/BothBreastsPhysics.java:9)
- [ ] `BothBreastsPhysics.right(0)`: its class isn't translated (it uses BreastPhysics, which isn't translated (it uses Minecraft's `Pose`)) (com/wildfire/client/physics/BothBreastsPhysics.java:9)

### `BreastPhysics`: it uses Minecraft's `Pose`

- [x] `BreastPhysics.TIGHTNESS_REDUCTION_FACTOR` (com/wildfire/client/physics/BreastPhysics.java:26)
- [ ] `BreastPhysics.BreastPhysics(1)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:52)
- [ ] `BreastPhysics.vehicleSuppressesRotation(1)`: its body couldn't be read: expected `:` but found `var5` (line 58) (com/wildfire/client/physics/BreastPhysics.java:56)
- [ ] `BreastPhysics.shouldUseVehicleYaw(2)`: it uses Minecraft's `LivingEntity` (com/wildfire/client/physics/BreastPhysics.java:65)
- [ ] `BreastPhysics.calcRotation(2)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:69)
- [ ] `BreastPhysics.update(2)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:85)
- [ ] `BreastPhysics.simplifiedTick(2)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:142)
- [ ] `BreastPhysics.tickMovement(5)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:156)
- [ ] `BreastPhysics.tickPose(2)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:178)
- [ ] `BreastPhysics.tickVehicle(4)`: its body couldn't be read: expected `:` but found `boat` (line 193) (com/wildfire/client/physics/BreastPhysics.java:191)
- [ ] `BreastPhysics.tickArmSwing(3)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:235)
- [ ] `BreastPhysics.finishTick(0)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:264)
- [ ] `BreastPhysics.getPrePositionY(0)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:300)
- [ ] `BreastPhysics.getPositionY(0)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:304)
- [ ] `BreastPhysics.getPrePositionX(0)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:308)
- [ ] `BreastPhysics.getPositionX(0)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:312)
- [ ] `BreastPhysics.getBounceRotation(0)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:316)
- [ ] `BreastPhysics.getPreBounceRotation(0)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:320)
- [ ] `BreastPhysics.getBreastSize(0)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:324)
- [ ] `BreastPhysics.getPreBreastSize(0)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:328)
- [ ] `BreastPhysics.clampMovement(1)`: its class isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/physics/BreastPhysics.java:332)
- [x] `BreastPhysics.distanceFromMedian(3)` (com/wildfire/client/physics/BreastPhysics.java:336)
- [ ] `BreastPhysics.getSwingState(1)`: it uses SwingState, which isn't translated (it uses Minecraft's `HumanoidArm`) (com/wildfire/client/physics/BreastPhysics.java:358)

### `BreastPhysics.SwingState`: it uses Minecraft's `HumanoidArm`

- [ ] `BreastPhysics.SwingState.SwingState(6)`: its class isn't translated (it uses Minecraft's `HumanoidArm`) (com/wildfire/client/physics/BreastPhysics.java:381)
- [ ] `BreastPhysics.SwingState.isSwinging(0)`: its class isn't translated (it uses Minecraft's `HumanoidArm`) (com/wildfire/client/physics/BreastPhysics.java:381)
- [ ] `BreastPhysics.SwingState.tick(0)`: its class isn't translated (it uses Minecraft's `HumanoidArm`) (com/wildfire/client/physics/BreastPhysics.java:381)
- [ ] `BreastPhysics.SwingState.duration(0)`: its class isn't translated (it uses Minecraft's `HumanoidArm`) (com/wildfire/client/physics/BreastPhysics.java:381)
- [ ] `BreastPhysics.SwingState.arm(0)`: its class isn't translated (it uses Minecraft's `HumanoidArm`) (com/wildfire/client/physics/BreastPhysics.java:381)
- [ ] `BreastPhysics.SwingState.amplifier(0)`: its class isn't translated (it uses Minecraft's `HumanoidArm`) (com/wildfire/client/physics/BreastPhysics.java:381)
- [ ] `BreastPhysics.SwingState.xAmplifier(0)`: its class isn't translated (it uses Minecraft's `HumanoidArm`) (com/wildfire/client/physics/BreastPhysics.java:381)

### `BreastModel`: it extends Minecraft's `Model`

- [ ] `BreastModel.DUMMY_PART`: it uses Minecraft's `ModelPart` (com/wildfire/client/render/BreastModel.java:15)
- [ ] `BreastModel.BreastModel(1)`: its class isn't translated (it extends Minecraft's `Model`) (com/wildfire/client/render/BreastModel.java:22)
- [ ] `BreastModel.renderToBuffer(5)`: its class isn't translated (it extends Minecraft's `Model`) (com/wildfire/client/render/BreastModel.java:27)

### `BreastSide`: its constants carry values

- [ ] `BreastSide.BreastSide(1)`: its class isn't translated (its constants carry values) (com/wildfire/client/render/BreastSide.java:9)
- [ ] `BreastSide.leftOrNegate(1)`: its class isn't translated (its constants carry values) (com/wildfire/client/render/BreastSide.java:13)
- [ ] `BreastSide.forSide(2)`: its class isn't translated (its constants carry values) (com/wildfire/client/render/BreastSide.java:17)
- [ ] `BreastSide.forSide(2)`: its class isn't translated (its constants carry values) (com/wildfire/client/render/BreastSide.java:21)

### `DebugFactLine`: it implements `DebugLine`

- [ ] `DebugFactLine.DebugFactLine(2)`: its class isn't translated (it implements `DebugLine`) (com/wildfire/client/render/debug/DebugFactLine.java:11)
- [ ] `DebugFactLine.addToDisplay(2)`: its class isn't translated (it implements `DebugLine`) (com/wildfire/client/render/debug/DebugFactLine.java:17)
- [ ] `DebugFactLine.name(0)`: its class isn't translated (it implements `DebugLine`) (com/wildfire/client/render/debug/DebugFactLine.java:10)
- [ ] `DebugFactLine.fact(0)`: its class isn't translated (it implements `DebugLine`) (com/wildfire/client/render/debug/DebugFactLine.java:10)

### `DebugFactLine.Fact`

- [ ] `DebugFactLine.Fact.text(1)`: it's overloaded with the same number of parameters (com/wildfire/client/render/debug/DebugFactLine.java:26)
- [ ] `DebugFactLine.Fact.text(1)`: it's overloaded with the same number of parameters (com/wildfire/client/render/debug/DebugFactLine.java:31)
- [ ] `DebugFactLine.Fact.value(1)`: it's overloaded with the same number of parameters (com/wildfire/client/render/debug/DebugFactLine.java:36)
- [ ] `DebugFactLine.Fact.value(1)`: it's overloaded with the same number of parameters (com/wildfire/client/render/debug/DebugFactLine.java:41)
- [ ] `DebugFactLine.Fact.value(1)`: it's overloaded with the same number of parameters (com/wildfire/client/render/debug/DebugFactLine.java:46)
- [ ] `DebugFactLine.Fact.formattedValue(2)`: it uses `Object` (com/wildfire/client/render/debug/DebugFactLine.java:51)
- [ ] `DebugFactLine.Fact.value(2)`: it uses Minecraft's `ChatFormatting` (com/wildfire/client/render/debug/DebugFactLine.java:56)
- [ ] `DebugFactLine.Fact.value(1)`: it's overloaded with the same number of parameters (com/wildfire/client/render/debug/DebugFactLine.java:60)
- [ ] `DebugFactLine.Fact.value(1)`: it's overloaded with the same number of parameters (com/wildfire/client/render/debug/DebugFactLine.java:64)
- [ ] `DebugFactLine.Fact.value(1)`: it's overloaded with the same number of parameters (com/wildfire/client/render/debug/DebugFactLine.java:68)
- [ ] `DebugFactLine.Fact.value(1)`: it's overloaded with the same number of parameters (com/wildfire/client/render/debug/DebugFactLine.java:73)
- [x] `DebugFactLine.Fact.result(0)` (com/wildfire/client/render/debug/DebugFactLine.java:77)

### `DebugGroup`

- [ ] `DebugGroup.DebugGroup(5)`: it uses Minecraft's `Component` (com/wildfire/client/render/debug/DebugGroup.java:15)
- [x] `DebugGroup.name(0)` (com/wildfire/client/render/debug/DebugGroup.java:20)
- [x] `DebugGroup.id(0)` (com/wildfire/client/render/debug/DebugGroup.java:24)
- [ ] `DebugGroup.builder(0)`: it uses Builder, which isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/render/debug/DebugGroup.java:28)

### `DebugGroup.Builder`: it uses Minecraft's `Component`

- [ ] `DebugGroup.Builder.LEGACY_PREFIX`: it uses Minecraft's `ChatFormatting`.GRAY (com/wildfire/client/render/debug/DebugGroup.java:33)
- [ ] `DebugGroup.Builder.PREFIX`: it uses Minecraft's `Component` (com/wildfire/client/render/debug/DebugGroup.java:49)
- [ ] `DebugGroup.Builder.Builder(0)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/render/debug/DebugGroup.java:61)
- [ ] `DebugGroup.Builder.id(1)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/render/debug/DebugGroup.java:64)
- [ ] `DebugGroup.Builder.named(1)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/render/debug/DebugGroup.java:69)
- [ ] `DebugGroup.Builder.preferredSide(1)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/render/debug/DebugGroup.java:75)
- [ ] `DebugGroup.Builder.accentColor(1)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/render/debug/DebugGroup.java:80)
- [ ] `DebugGroup.Builder.build(0)`: its class isn't translated (it uses Minecraft's `Component`) (com/wildfire/client/render/debug/DebugGroup.java:85)

### `DebugGroup.Side`


### `DebugLine`: it's an interface

- [ ] `DebugLine.fact(2)`: it uses DebugLine, which isn't translated (it's an interface) (com/wildfire/client/render/debug/DebugLine.java:7)
- [ ] `DebugLine.literal(1)`: it uses DebugLine, which isn't translated (it's an interface) (com/wildfire/client/render/debug/DebugLine.java:11)
- [ ] `DebugLine.addToDisplay(2)`: it has no body (com/wildfire/client/render/debug/DebugLine.java:15)

### `DebugLine.Literal`: it implements `DebugLine`

- [ ] `DebugLine.Literal.Literal(1)`: its class isn't translated (it implements `DebugLine`) (com/wildfire/client/render/debug/DebugLine.java:17)
- [ ] `DebugLine.Literal.addToDisplay(2)`: its class isn't translated (it implements `DebugLine`) (com/wildfire/client/render/debug/DebugLine.java:18)
- [ ] `DebugLine.Literal.value(0)`: its class isn't translated (it implements `DebugLine`) (com/wildfire/client/render/debug/DebugLine.java:17)

### `DebugLines`: it uses DebugLine, which isn't translated (it's an interface)

- [ ] `DebugLines.DebugLines(1)`: its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)) (com/wildfire/client/render/debug/DebugLines.java:13)
- [ ] `DebugLines.DebugLines(0)`: its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)) (com/wildfire/client/render/debug/DebugLines.java:17)
- [ ] `DebugLines.addFirst(1)`: its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)) (com/wildfire/client/render/debug/DebugLines.java:21)
- [ ] `DebugLines.add(1)`: its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)) (com/wildfire/client/render/debug/DebugLines.java:26)
- [ ] `DebugLines.add(2)`: its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)) (com/wildfire/client/render/debug/DebugLines.java:31)
- [ ] `DebugLines.addAll(1)`: its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)) (com/wildfire/client/render/debug/DebugLines.java:36)
- [ ] `DebugLines.addHeader(1)`: its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)) (com/wildfire/client/render/debug/DebugLines.java:41)
- [ ] `DebugLines.fact(2)`: its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)) (com/wildfire/client/render/debug/DebugLines.java:45)
- [ ] `DebugLines.literal(1)`: its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)) (com/wildfire/client/render/debug/DebugLines.java:49)
- [ ] `DebugLines.submit(2)`: its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)) (com/wildfire/client/render/debug/DebugLines.java:53)

### `GenderDebugHudEntry`: it implements `WildfireDebugEntry`

- [x] `GenderDebugHudEntry.SELF` (com/wildfire/client/render/debug/GenderDebugHudEntry.java:27)
- [x] `GenderDebugHudEntry.OTHER` (com/wildfire/client/render/debug/GenderDebugHudEntry.java:28)
- [ ] `GenderDebugHudEntry.GenderDebugHudEntry(1)`: its class isn't translated (it implements `WildfireDebugEntry`) (com/wildfire/client/render/debug/GenderDebugHudEntry.java:34)
- [ ] `GenderDebugHudEntry.id(0)`: its class isn't translated (it implements `WildfireDebugEntry`) (com/wildfire/client/render/debug/GenderDebugHudEntry.java:51)
- [ ] `GenderDebugHudEntry.display(4)`: its class isn't translated (it implements `WildfireDebugEntry`) (com/wildfire/client/render/debug/GenderDebugHudEntry.java:56)
- [ ] `GenderDebugHudEntry.addEquippedChestplate(3)`: its class isn't translated (it implements `WildfireDebugEntry`) (com/wildfire/client/render/debug/GenderDebugHudEntry.java:70)

### `PhysicsDebugHudEntry`: it implements `WildfireDebugEntry`

- [x] `PhysicsDebugHudEntry.ID` (com/wildfire/client/render/debug/PhysicsDebugHudEntry.java:19)
- [ ] `PhysicsDebugHudEntry.GROUP`: it calls DebugGroup.builder, which isn't translated (com/wildfire/client/render/debug/PhysicsDebugHudEntry.java:20)
- [ ] `PhysicsDebugHudEntry.id(0)`: its class isn't translated (it implements `WildfireDebugEntry`) (com/wildfire/client/render/debug/PhysicsDebugHudEntry.java:26)
- [ ] `PhysicsDebugHudEntry.display(4)`: its class isn't translated (it implements `WildfireDebugEntry`) (com/wildfire/client/render/debug/PhysicsDebugHudEntry.java:31)
- [ ] `PhysicsDebugHudEntry.add(3)`: its class isn't translated (it implements `WildfireDebugEntry`) (com/wildfire/client/render/debug/PhysicsDebugHudEntry.java:59)

### `WildfireDebugEntry`: it's an interface

- [ ] `WildfireDebugEntry.id(0)`: it has no body (com/wildfire/client/render/debug/WildfireDebugEntry.java:7)

### `GenderArmorLayer`: it's generic

- [ ] `GenderArmorLayer.GenderArmorLayer(2)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderArmorLayer.java:31)
- [ ] `GenderArmorLayer.submit(6)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderArmorLayer.java:36)
- [ ] `GenderArmorLayer.isArmorStand(1)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderArmorLayer.java:58)
- [ ] `GenderArmorLayer.renderArmor(7)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderArmorLayer.java:62)
- [ ] `GenderArmorLayer.isLayerVisible(2)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderArmorLayer.java:86)
- [ ] `GenderArmorLayer.resizeBox(2)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderArmorLayer.java:91)
- [ ] `GenderArmorLayer.setupTransformations(5)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderArmorLayer.java:102)

### `GenderLayer`: it's generic

- [ ] `GenderLayer.BREAST_SIDES`: it uses BreastSide, which isn't translated (its constants carry values) (com/wildfire/client/render/GenderLayer.java:27)
- [ ] `GenderLayer.GenderLayer(1)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderLayer.java:54)
- [ ] `GenderLayer.submit(6)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderLayer.java:59)
- [ ] `GenderLayer.setupRender(2)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderLayer.java:75)
- [ ] `GenderLayer.isLayerVisible(2)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderLayer.java:131)
- [ ] `GenderLayer.resizeBox(2)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderLayer.java:135)
- [ ] `GenderLayer.setupTransformations(5)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderLayer.java:151)
- [ ] `GenderLayer.renderBreast(7)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderLayer.java:203)
- [ ] `GenderLayer.renderSides(8)`: its class isn't translated (it's generic) (com/wildfire/client/render/GenderLayer.java:225)

### `GenderLayer.BreastSideRenderer`: it's an interface

- [ ] `GenderLayer.BreastSideRenderer.render(7)`: it has no body (com/wildfire/client/render/GenderLayer.java:249)

### `GenderRenderState`: it uses Gender, which isn't translated (its constants carry values)

- [ ] `GenderRenderState.GenderRenderState(4)`: its class isn't translated (it uses Gender, which isn't translated (its constants carry values)) (com/wildfire/client/render/GenderRenderState.java:45)

### `GenderRenderState.BreastPhysicsState`

- [ ] `GenderRenderState.BreastPhysicsState.BreastPhysicsState(1)`: it uses BreastPhysics, which isn't translated (it uses Minecraft's `Pose`) (com/wildfire/client/render/GenderRenderState.java:92)
- [ ] `GenderRenderState.BreastPhysicsState.getPositionY(0)`: unknown static GenderRenderState.this (com/wildfire/client/render/GenderRenderState.java:103)
- [ ] `GenderRenderState.BreastPhysicsState.getPositionX(0)`: unknown static GenderRenderState.this (com/wildfire/client/render/GenderRenderState.java:107)
- [ ] `GenderRenderState.BreastPhysicsState.getBounceRotation(0)`: unknown static GenderRenderState.this (com/wildfire/client/render/GenderRenderState.java:111)
- [ ] `GenderRenderState.BreastPhysicsState.getBreastSize(0)`: unknown static GenderRenderState.this (com/wildfire/client/render/GenderRenderState.java:115)

### `WildfireModelRenderer`

- [x] `WildfireModelRenderer.WildfireModelRenderer(0)` (com/wildfire/client/render/WildfireModelRenderer.java:17)
- [ ] `WildfireModelRenderer.renderBox(6)`: it uses ModelBox, which isn't translated (it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))) (com/wildfire/client/render/WildfireModelRenderer.java:21)

### `WildfireModelRenderer.BreastModelBox`: it extends `ModelBox`

- [ ] `WildfireModelRenderer.BreastModelBox.BreastModelBox(10)`: its class isn't translated (it extends `ModelBox`) (com/wildfire/client/render/WildfireModelRenderer.java:44)

### `WildfireModelRenderer.ModelBox`: it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))

- [ ] `WildfireModelRenderer.ModelBox.ModelBox(11)`: its class isn't translated (it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))) (com/wildfire/client/render/WildfireModelRenderer.java:59)
- [ ] `WildfireModelRenderer.ModelBox.initQuads(14)`: its class isn't translated (it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))) (com/wildfire/client/render/WildfireModelRenderer.java:95)

### `WildfireModelRenderer.OverlayModelBox`: it extends `ModelBox`

- [ ] `WildfireModelRenderer.OverlayModelBox.OverlayModelBox(10)`: its class isn't translated (it extends `ModelBox`) (com/wildfire/client/render/WildfireModelRenderer.java:135)

### `WildfireModelRenderer.PositionTextureVertex`

- [x] `WildfireModelRenderer.PositionTextureVertex.PositionTextureVertex(5)` (com/wildfire/client/render/WildfireModelRenderer.java:140)
- [x] `WildfireModelRenderer.PositionTextureVertex.withTexturePosition(2)` (com/wildfire/client/render/WildfireModelRenderer.java:141)
- [x] `WildfireModelRenderer.PositionTextureVertex.x(0)` (com/wildfire/client/render/WildfireModelRenderer.java:140)
- [x] `WildfireModelRenderer.PositionTextureVertex.y(0)` (com/wildfire/client/render/WildfireModelRenderer.java:140)
- [x] `WildfireModelRenderer.PositionTextureVertex.z(0)` (com/wildfire/client/render/WildfireModelRenderer.java:140)
- [x] `WildfireModelRenderer.PositionTextureVertex.u(0)` (com/wildfire/client/render/WildfireModelRenderer.java:140)
- [x] `WildfireModelRenderer.PositionTextureVertex.v(0)` (com/wildfire/client/render/WildfireModelRenderer.java:140)

### `WildfireModelRenderer.TexturedQuad`

- [ ] `WildfireModelRenderer.TexturedQuad.TexturedQuad(8)`: it uses UVDirection, which isn't translated (its constants carry values) (com/wildfire/client/render/WildfireModelRenderer.java:151)

### `GenderArmorResourceManager`: it extends Minecraft's `SimpleJsonResourceReloadListener`

- [x] `GenderArmorResourceManager.ID` (com/wildfire/client/resources/GenderArmorResourceManager.java:22)
- [ ] `GenderArmorResourceManager.INSTANCE`: it uses GenderArmorResourceManager, which isn't translated (it extends Minecraft's `SimpleJsonResourceReloadListener`) (com/wildfire/client/resources/GenderArmorResourceManager.java:23)
- [ ] `GenderArmorResourceManager.LEGACY`: it uses GenderArmorResourceManager, which isn't translated (it extends Minecraft's `SimpleJsonResourceReloadListener`) (com/wildfire/client/resources/GenderArmorResourceManager.java:25)
- [ ] `GenderArmorResourceManager.GenderArmorResourceManager(0)`: its class isn't translated (it extends Minecraft's `SimpleJsonResourceReloadListener`) (com/wildfire/client/resources/GenderArmorResourceManager.java:30)
- [ ] `GenderArmorResourceManager.GenderArmorResourceManager(2)`: its class isn't translated (it extends Minecraft's `SimpleJsonResourceReloadListener`) (com/wildfire/client/resources/GenderArmorResourceManager.java:34)
- [ ] `GenderArmorResourceManager.prepare(2)`: its class isn't translated (it extends Minecraft's `SimpleJsonResourceReloadListener`) (com/wildfire/client/resources/GenderArmorResourceManager.java:40)
- [ ] `GenderArmorResourceManager.apply(3)`: its class isn't translated (it extends Minecraft's `SimpleJsonResourceReloadListener`) (com/wildfire/client/resources/GenderArmorResourceManager.java:55)
- [ ] `GenderArmorResourceManager.get(1)`: it uses IGenderArmor, which isn't translated (it's an interface) (com/wildfire/client/resources/GenderArmorResourceManager.java:59)
- [ ] `GenderArmorResourceManager.get(1)`: it uses IGenderArmor, which isn't translated (it's an interface) (com/wildfire/client/resources/GenderArmorResourceManager.java:63)

### `WildfireClientEventHandler`

- [x] `WildfireClientEventHandler.timer` (com/wildfire/client/WildfireClientEventHandler.java:51)
- [x] `WildfireClientEventHandler.WildfireClientEventHandler(0)` (com/wildfire/client/WildfireClientEventHandler.java:53)
- [ ] `WildfireClientEventHandler.onPlayerNametag(4)`: it uses Minecraft's `AvatarRenderState` (com/wildfire/client/WildfireClientEventHandler.java:57)
- [ ] `WildfireClientEventHandler.renderTooltip(3)`: it calls ClientConfig.config, which isn't translated (com/wildfire/client/WildfireClientEventHandler.java:76)
- [ ] `WildfireClientEventHandler.renderHud(2)`: `instanceof` (com/wildfire/client/WildfireClientEventHandler.java:92)
- [ ] `WildfireClientEventHandler.onEntityUnload(2)`: it uses Minecraft's `Entity` (com/wildfire/client/WildfireClientEventHandler.java:105)
- [ ] `WildfireClientEventHandler.onClientTick(1)`: it uses PlayerConfigHolder, which isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/client/WildfireClientEventHandler.java:111)
- [ ] `WildfireClientEventHandler.clientDisconnect(0)`: it calls WildfireClientAPI.players, which isn't translated (com/wildfire/client/WildfireClientEventHandler.java:140)
- [ ] `WildfireClientEventHandler.clientJoin(1)`: it calls ClientConfig.config, which isn't translated (com/wildfire/client/WildfireClientEventHandler.java:146)
- [ ] `WildfireClientEventHandler.onEntityTick(1)`: it uses Minecraft's `LivingEntity` (com/wildfire/client/WildfireClientEventHandler.java:155)
- [ ] `WildfireClientEventHandler.addAvatarRenderLayers(3)`: Minecraft's AvatarRenderer kept in a variable or field (com/wildfire/client/WildfireClientEventHandler.java:166)
- [ ] `WildfireClientEventHandler.addArmorStandRenderLayers(3)`: it uses Minecraft's `ArmorStandRenderer` (com/wildfire/client/WildfireClientEventHandler.java:177)

### `WildfireClientHelper`

- [x] `WildfireClientHelper.WildfireClientHelper(0)` (com/wildfire/client/WildfireClientHelper.java:10)
- [ ] `WildfireClientHelper.getArmorConfig(1)`: it uses IGenderArmor, which isn't translated (it's an interface) (com/wildfire/client/WildfireClientHelper.java:14)

### `WildfireGenderClient`

- [ ] `WildfireGenderClient.LOAD_EXECUTOR`: it calls Minecraft's `Util`.ioPool (com/wildfire/client/WildfireGenderClient.java:25)
- [ ] `WildfireGenderClient.tryMigrate(0)`: it calls WildfireGenderClient.tryMigrate, which isn't translated (com/wildfire/client/WildfireGenderClient.java:27)
- [ ] `WildfireGenderClient.tryMigrate(2)`: unknown static LoaderAgnostics.INSTANCE (com/wildfire/client/WildfireGenderClient.java:32)
- [ ] `WildfireGenderClient.loadGenderInfo(3)`: it uses PlayerConfigHolder, which isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/client/WildfireGenderClient.java:49)
- [ ] `WildfireGenderClient.loadGenderInfo(3)`: it uses PlayerConfigHolder, which isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/client/WildfireGenderClient.java:54)
- [ ] `WildfireGenderClient.getNametag(1)`: it uses `UUID` (java.util) (com/wildfire/client/WildfireGenderClient.java:81)

### `WildfireKeyBindings`: it's an interface

- [ ] `WildfireKeyBindings.createConfigKeyBind(1)`: Minecraft's KeyMapping kept in a variable or field (com/wildfire/client/WildfireKeyBindings.java:16)
- [ ] `WildfireKeyBindings.createToggleKeybind(1)`: Minecraft's KeyMapping kept in a variable or field (com/wildfire/client/WildfireKeyBindings.java:21)
- [ ] `WildfireKeyBindings.category(0)`: it has no body (com/wildfire/client/WildfireKeyBindings.java:26)
- [ ] `WildfireKeyBindings.configKey(0)`: it has no body (com/wildfire/client/WildfireKeyBindings.java:28)
- [ ] `WildfireKeyBindings.toggleKey(0)`: it has no body (com/wildfire/client/WildfireKeyBindings.java:30)

### `AbstractWildfireCommand`: it's generic

- [ ] `AbstractWildfireCommand.AbstractWildfireCommand(1)`: its class isn't translated (it's generic) (com/wildfire/common/command/AbstractWildfireCommand.java:23)
- [ ] `AbstractWildfireCommand.send(2)`: its class isn't translated (it's generic) (com/wildfire/common/command/AbstractWildfireCommand.java:27)
- [ ] `AbstractWildfireCommand.getOrDefault(4)`: it's generic (com/wildfire/common/command/AbstractWildfireCommand.java:31)
- [ ] `AbstractWildfireCommand.sendHelp(3)`: its class isn't translated (it's generic) (com/wildfire/common/command/AbstractWildfireCommand.java:44)
- [ ] `AbstractWildfireCommand.boundedFloat(1)`: its body couldn't be read: expected `)` but found `(` (line 63) (com/wildfire/common/command/AbstractWildfireCommand.java:62)
- [ ] `AbstractWildfireCommand.boolArgumentType(0)`: it uses Minecraft's `ArgumentType` (com/wildfire/common/command/AbstractWildfireCommand.java:74)
- [ ] `AbstractWildfireCommand.stringEnumArgument(1)`: it's generic (com/wildfire/common/command/AbstractWildfireCommand.java:78)

### `CommandHelper`: it's an interface

- [ ] `CommandHelper.literal(1)`: it has no body (com/wildfire/common/command/CommandHelper.java:11)
- [ ] `CommandHelper.argument(2)`: it has no body (com/wildfire/common/command/CommandHelper.java:13)
- [ ] `CommandHelper.getPlayer(1)`: it has no body (com/wildfire/common/command/CommandHelper.java:15)
- [ ] `CommandHelper.sendSystemMessage(2)`: it has no body (com/wildfire/common/command/CommandHelper.java:17)
- [ ] `CommandHelper.sendFailure(2)`: it has no body (com/wildfire/common/command/CommandHelper.java:19)

### `GenderSuggestionProvider`

- [ ] `GenderSuggestionProvider.INSTANCE`: it uses Minecraft's `SuggestionProvider` (com/wildfire/common/command/mannequins/GenderSuggestionProvider.java:11)
- [x] `GenderSuggestionProvider.GenderSuggestionProvider(0)` (com/wildfire/common/command/mannequins/GenderSuggestionProvider.java:13)
- [ ] `GenderSuggestionProvider.getSuggestionProvider(0)`: it uses Minecraft's `SuggestionProvider` (com/wildfire/common/command/mannequins/GenderSuggestionProvider.java:16)
- [ ] `GenderSuggestionProvider.names(0)`: it uses `Stream` (java.util.stream) (com/wildfire/common/command/mannequins/GenderSuggestionProvider.java:20)

### `MannequinCommands`: it extends `AbstractWildfireCommand` (com.wildfire.common.command)

- [ ] `MannequinCommands.NOT_A_MANNEQUIN`: it uses Minecraft's `SimpleCommandExceptionType` (com/wildfire/common/command/mannequins/MannequinCommands.java:27)
- [ ] `MannequinCommands.TARGET_NOT_AVATAR`: it uses Minecraft's `SimpleCommandExceptionType` (com/wildfire/common/command/mannequins/MannequinCommands.java:28)
- [ ] `MannequinCommands.MannequinCommands(1)`: its class isn't translated (it extends `AbstractWildfireCommand` (com.wildfire.common.command)) (com/wildfire/common/command/mannequins/MannequinCommands.java:30)
- [ ] `MannequinCommands.createNode(0)`: its class isn't translated (it extends `AbstractWildfireCommand` (com.wildfire.common.command)) (com/wildfire/common/command/mannequins/MannequinCommands.java:34)
- [ ] `MannequinCommands.getMannequin(1)`: its class isn't translated (it extends `AbstractWildfireCommand` (com.wildfire.common.command)) (com/wildfire/common/command/mannequins/MannequinCommands.java:68)
- [ ] `MannequinCommands.getCopyTarget(1)`: its class isn't translated (it extends `AbstractWildfireCommand` (com.wildfire.common.command)) (com/wildfire/common/command/mannequins/MannequinCommands.java:76)
- [ ] `MannequinCommands.editMannequin(1)`: its class isn't translated (it extends `AbstractWildfireCommand` (com.wildfire.common.command)) (com/wildfire/common/command/mannequins/MannequinCommands.java:88)
- [ ] `MannequinCommands.copyAllOntoMannequin(1)`: its class isn't translated (it extends `AbstractWildfireCommand` (com.wildfire.common.command)) (com/wildfire/common/command/mannequins/MannequinCommands.java:100)
- [ ] `MannequinCommands.copy(3)`: it's generic (com/wildfire/common/command/mannequins/MannequinCommands.java:130)
- [ ] `MannequinCommands.setter(2)`: it's generic (com/wildfire/common/command/mannequins/MannequinCommands.java:135)

### `MannequinComponent`: it's generic

- [ ] `MannequinComponent.MannequinComponent(5)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:26)
- [ ] `MannequinComponent.builder(0)`: it's generic (com/wildfire/common/command/mannequins/MannequinComponent.java:40)
- [ ] `MannequinComponent.builder(1)`: it's generic (com/wildfire/common/command/mannequins/MannequinComponent.java:44)
- [ ] `MannequinComponent.name(0)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:48)
- [ ] `MannequinComponent.rawValue(1)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:52)
- [ ] `MannequinComponent.formattedValue(1)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:56)
- [ ] `MannequinComponent.argument(2)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:61)
- [ ] `MannequinComponent.update(3)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:70)
- [ ] `MannequinComponent.update(2)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:75)

### `MannequinComponent.Builder`: it's generic

- [ ] `MannequinComponent.Builder.argument(1)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:87)
- [ ] `MannequinComponent.Builder.name(1)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:92)
- [ ] `MannequinComponent.Builder.name(1)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:97)
- [ ] `MannequinComponent.Builder.getter(1)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:101)
- [ ] `MannequinComponent.Builder.parser(1)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:106)
- [ ] `MannequinComponent.Builder.parser(1)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:111)
- [ ] `MannequinComponent.Builder.suggests(1)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:116)
- [ ] `MannequinComponent.Builder.build(0)`: its class isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponent.java:121)

### `MannequinComponent.ConfigValueGetter`: it's an interface

- [ ] `MannequinComponent.ConfigValueGetter.get(1)`: it has no body (com/wildfire/common/command/mannequins/MannequinComponent.java:132)

### `MannequinComponent.Parser`: it's an interface

- [ ] `MannequinComponent.Parser.of(1)`: it's generic (com/wildfire/common/command/mannequins/MannequinComponent.java:137)
- [ ] `MannequinComponent.Parser.parse(2)`: it has no body (com/wildfire/common/command/mannequins/MannequinComponent.java:141)

### `MannequinComponents`

- [ ] `MannequinComponents.INVALID_GENDER_INPUT`: it uses Minecraft's `DynamicCommandExceptionType` (com/wildfire/common/command/mannequins/MannequinComponents.java:18)
- [ ] `MannequinComponents.components`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:19)
- [ ] `MannequinComponents.GENDER`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:20)
- [ ] `MannequinComponents.BREAST_SIZE`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:37)
- [ ] `MannequinComponents.BREAST_OFFSET_X`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:44)
- [ ] `MannequinComponents.BREAST_OFFSET_Y`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:51)
- [ ] `MannequinComponents.BREAST_OFFSET_Z`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:58)
- [ ] `MannequinComponents.BREAST_CLEAVAGE`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:65)
- [ ] `MannequinComponents.SHOW_IN_ARMOR`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:72)
- [ ] `MannequinComponents.PHYSICS`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:79)
- [ ] `MannequinComponents.PHYSICS_BOUNCE`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:86)
- [ ] `MannequinComponents.PHYSICS_FLOPPY`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:93)
- [ ] `MannequinComponents.PHYSICS_UNIBOOB`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:100)
- [ ] `MannequinComponents.HURT_SOUNDS`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:107)
- [ ] `MannequinComponents.VOICE_PITCH`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:114)
- [ ] `MannequinComponents.register(1)`: it's generic (com/wildfire/common/command/mannequins/MannequinComponents.java:122)
- [ ] `MannequinComponents.components(0)`: it uses MannequinComponent, which isn't translated (it's generic) (com/wildfire/common/command/mannequins/MannequinComponents.java:127)
- [x] `MannequinComponents.MannequinComponents(0)` (com/wildfire/common/command/mannequins/MannequinComponents.java:131)

### `ServerCommandHelper`: it's an interface

- [ ] `ServerCommandHelper.getPlayer(1)`: it has no body (com/wildfire/common/command/ServerCommandHelper.java:13)
- [ ] `ServerCommandHelper.requirePermissions(1)`: its class isn't translated (it's an interface) (com/wildfire/common/command/ServerCommandHelper.java:15)

### `ServerCommandHelper.CommandPermission`: it uses Minecraft's `Permission`

- [ ] `ServerCommandHelper.CommandPermission.CommandPermission(2)`: its class isn't translated (it uses Minecraft's `Permission`) (com/wildfire/common/command/ServerCommandHelper.java:19)
- [ ] `ServerCommandHelper.CommandPermission.key(0)`: its class isn't translated (it uses Minecraft's `Permission`) (com/wildfire/common/command/ServerCommandHelper.java:19)
- [ ] `ServerCommandHelper.CommandPermission.vanilla(0)`: its class isn't translated (it uses Minecraft's `Permission`) (com/wildfire/common/command/ServerCommandHelper.java:19)

### `WildfireServerCommand`: it extends `AbstractWildfireCommand`

- [ ] `WildfireServerCommand.WildfireServerCommand(1)`: its class isn't translated (it extends `AbstractWildfireCommand`) (com/wildfire/common/command/WildfireServerCommand.java:36)
- [ ] `WildfireServerCommand.register(1)`: its class isn't translated (it extends `AbstractWildfireCommand`) (com/wildfire/common/command/WildfireServerCommand.java:41)
- [ ] `WildfireServerCommand.createDebugNode(0)`: its class isn't translated (it extends `AbstractWildfireCommand`) (com/wildfire/common/command/WildfireServerCommand.java:54)
- [ ] `WildfireServerCommand.syncStats(1)`: its class isn't translated (it extends `AbstractWildfireCommand`) (com/wildfire/common/command/WildfireServerCommand.java:68)
- [ ] `WildfireServerCommand.equipTrimmedChestplate(1)`: its class isn't translated (it extends `AbstractWildfireCommand`) (com/wildfire/common/command/WildfireServerCommand.java:103)
- [ ] `WildfireServerCommand.spawnArmorStand(1)`: its class isn't translated (it extends `AbstractWildfireCommand`) (com/wildfire/common/command/WildfireServerCommand.java:118)

### `ConfigTranslation`: it's an interface

- [ ] `ConfigTranslation.getTranslationKey(0)`: it has no body (com/wildfire/common/config/ConfigTranslation.java:6)
- [ ] `ConfigTranslation.title(0)`: it has no body (com/wildfire/common/config/ConfigTranslation.java:8)
- [ ] `ConfigTranslation.tooltip(0)`: it has no body (com/wildfire/common/config/ConfigTranslation.java:10)
- [ ] `ConfigTranslation.button(0)`: its class isn't translated (it's an interface) (com/wildfire/common/config/ConfigTranslation.java:12)
- [x] `ConfigTranslation.getSectionTitle(2)` (com/wildfire/common/config/ConfigTranslation.java:16)

### `Configuration`: it's generic

- [x] `Configuration.CONFIG_DIR` (com/wildfire/common/config/Configuration.java:22)
- [ ] `Configuration.Configuration(2)`: its class isn't translated (it's generic) (com/wildfire/common/config/Configuration.java:26)
- [ ] `Configuration.Configuration(3)`: its class isn't translated (it's generic) (com/wildfire/common/config/Configuration.java:30)
- [ ] `Configuration.supportsSaving(0)`: unknown static LoaderAgnostics.INSTANCE (com/wildfire/common/config/Configuration.java:44)
- [ ] `Configuration.exists(0)`: its class isn't translated (it's generic) (com/wildfire/common/config/Configuration.java:48)
- [ ] `Configuration.save(1)`: its class isn't translated (it's generic) (com/wildfire/common/config/Configuration.java:52)
- [ ] `Configuration.load(0)`: its class isn't translated (it's generic) (com/wildfire/common/config/Configuration.java:80)
- [ ] `Configuration.read(0)`: its class isn't translated (it's generic) (com/wildfire/common/config/Configuration.java:84)

### `ShowPlayerListMode`: its constants carry values

- [ ] `ShowPlayerListMode.BY_ID`: it uses ShowPlayerListMode, which isn't translated (its constants carry values) (com/wildfire/common/config/enums/ShowPlayerListMode.java:24)
- [ ] `ShowPlayerListMode.CODEC`: it uses Minecraft's `Codec` (com/wildfire/common/config/enums/ShowPlayerListMode.java:25)
- [ ] `ShowPlayerListMode.CODEC_OR_LEGACY`: it uses Minecraft's `Codec` (com/wildfire/common/config/enums/ShowPlayerListMode.java:26)
- [ ] `ShowPlayerListMode.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/common/config/enums/ShowPlayerListMode.java:27)
- [ ] `ShowPlayerListMode.ShowPlayerListMode(2)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/enums/ShowPlayerListMode.java:32)
- [ ] `ShowPlayerListMode.getSerializedName(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/enums/ShowPlayerListMode.java:37)
- [ ] `ShowPlayerListMode.next(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/enums/ShowPlayerListMode.java:41)
- [ ] `ShowPlayerListMode.isVisible(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/enums/ShowPlayerListMode.java:45)
- [ ] `ShowPlayerListMode.tooltip(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/enums/ShowPlayerListMode.java:53)
- [ ] `ShowPlayerListMode.getTranslatedName(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/enums/ShowPlayerListMode.java:59)

### `SyncVerbosity`: its constants carry values

- [ ] `SyncVerbosity.BY_ID`: it uses SyncVerbosity, which isn't translated (its constants carry values) (com/wildfire/common/config/enums/SyncVerbosity.java:23)
- [ ] `SyncVerbosity.CODEC`: it uses Minecraft's `Codec` (com/wildfire/common/config/enums/SyncVerbosity.java:24)
- [ ] `SyncVerbosity.CODEC_OR_LEGACY`: it uses Minecraft's `Codec` (com/wildfire/common/config/enums/SyncVerbosity.java:25)
- [ ] `SyncVerbosity.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/common/config/enums/SyncVerbosity.java:26)
- [ ] `SyncVerbosity.SyncVerbosity(1)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/enums/SyncVerbosity.java:30)
- [ ] `SyncVerbosity.getSerializedName(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/enums/SyncVerbosity.java:34)
- [ ] `SyncVerbosity.getTranslatedName(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/enums/SyncVerbosity.java:38)
- [ ] `SyncVerbosity.argumentType(0)`: it uses Minecraft's `ArgumentType` (com/wildfire/common/config/enums/SyncVerbosity.java:43)

### `SyncVerbosity.SyncVerbosityArgumentType`: it extends Minecraft's `StringRepresentableArgument`

- [ ] `SyncVerbosity.SyncVerbosityArgumentType.INSTANCE`: it uses SyncVerbosityArgumentType, which isn't translated (it extends Minecraft's `StringRepresentableArgument`) (com/wildfire/common/config/enums/SyncVerbosity.java:48)
- [ ] `SyncVerbosity.SyncVerbosityArgumentType.SyncVerbosityArgumentType(0)`: its class isn't translated (it extends Minecraft's `StringRepresentableArgument`) (com/wildfire/common/config/enums/SyncVerbosity.java:50)

### `GenderConfigTranslations`: its constants carry values

- [ ] `GenderConfigTranslations.GenderConfigTranslations(3)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/GenderConfigTranslations.java:44)
- [ ] `GenderConfigTranslations.GenderConfigTranslations(4)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/GenderConfigTranslations.java:48)
- [ ] `GenderConfigTranslations.GenderConfigTranslations(4)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/GenderConfigTranslations.java:52)
- [ ] `GenderConfigTranslations.getTranslationKey(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/GenderConfigTranslations.java:59)
- [ ] `GenderConfigTranslations.title(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/GenderConfigTranslations.java:64)
- [ ] `GenderConfigTranslations.tooltip(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/GenderConfigTranslations.java:69)
- [ ] `GenderConfigTranslations.button(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/GenderConfigTranslations.java:74)
- [ ] `GenderConfigTranslations.tooltipComponent(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/config/GenderConfigTranslations.java:79)

### `UVs`: it implements `Iterable`

- [ ] `UVs.LEFT_BREAST_UV_LAYOUT`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/common/config/UVs.java:18)
- [ ] `UVs.RIGHT_BREAST_UV_LAYOUT`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/common/config/UVs.java:21)
- [ ] `UVs.LEFT_BREAST_OVERLAY_UV_LAYOUT`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/common/config/UVs.java:24)
- [ ] `UVs.RIGHT_BREAST_OVERLAY_UV_LAYOUT`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/common/config/UVs.java:25)
- [ ] `UVs.CODEC`: it uses Minecraft's `Codec` (com/wildfire/common/config/UVs.java:26)
- [ ] `UVs.LEGACY_CODEC`: it uses Minecraft's `MapCodec` (com/wildfire/common/config/UVs.java:33)
- [ ] `UVs.CODEC_OR_LEGACY`: it uses Minecraft's `MapCodec` (com/wildfire/common/config/UVs.java:41)
- [ ] `UVs.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/common/config/UVs.java:42)
- [ ] `UVs.UVs(2)`: its class isn't translated (it implements `Iterable`) (com/wildfire/common/config/UVs.java:17)
- [ ] `UVs.createConfigKey(1)`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/common/config/UVs.java:44)
- [ ] `UVs.iterator(0)`: its class isn't translated (it implements `Iterable`) (com/wildfire/common/config/UVs.java:48)
- [ ] `UVs.reset(0)`: its class isn't translated (it implements `Iterable`) (com/wildfire/common/config/UVs.java:53)
- [ ] `UVs.skin(0)`: its class isn't translated (it implements `Iterable`) (com/wildfire/common/config/UVs.java:17)
- [ ] `UVs.overlay(0)`: its class isn't translated (it implements `Iterable`) (com/wildfire/common/config/UVs.java:17)

### `UVs.Layer`: it uses ConfigValue, which isn't translated (it's an interface)

- [ ] `UVs.Layer.Layer(2)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/common/config/UVs.java:76)
- [ ] `UVs.Layer.codec(2)`: it uses Minecraft's `Codec` (com/wildfire/common/config/UVs.java:77)
- [ ] `UVs.Layer.legacyCodec(4)`: it uses Minecraft's `MapCodec` (com/wildfire/common/config/UVs.java:86)
- [ ] `UVs.Layer.streamCodec(2)`: it uses Minecraft's `StreamCodec` (com/wildfire/common/config/UVs.java:96)
- [ ] `UVs.Layer.reset(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/common/config/UVs.java:106)
- [ ] `UVs.Layer.left(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/common/config/UVs.java:76)
- [ ] `UVs.Layer.right(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/common/config/UVs.java:76)

### `UVs.LayoutIterator`: it implements `Iterator` (java.util)

- [ ] `UVs.LayoutIterator.hasNext(0)`: its class isn't translated (it implements `Iterator` (java.util)) (com/wildfire/common/config/UVs.java:114)
- [ ] `UVs.LayoutIterator.next(0)`: its class isn't translated (it implements `Iterator` (java.util)) (com/wildfire/common/config/UVs.java:119)

### `ConfigRange`: it's generic

- [ ] `ConfigRange.ConfigRange(2)`: its class isn't translated (it's generic) (com/wildfire/common/config/validator/ConfigRange.java:6)
- [ ] `ConfigRange.validate(1)`: its class isn't translated (it's generic) (com/wildfire/common/config/validator/ConfigRange.java:7)
- [ ] `ConfigRange.codecValidation(1)`: its class isn't translated (it's generic) (com/wildfire/common/config/validator/ConfigRange.java:11)
- [ ] `ConfigRange.minInclusive(0)`: its class isn't translated (it's generic) (com/wildfire/common/config/validator/ConfigRange.java:6)
- [ ] `ConfigRange.maxInclusive(0)`: its class isn't translated (it's generic) (com/wildfire/common/config/validator/ConfigRange.java:6)

### `ConfigValidator`: it's an interface

- [ ] `ConfigValidator.validate(1)`: it has no body (com/wildfire/common/config/validator/ConfigValidator.java:6)
- [ ] `ConfigValidator.codecValidation(1)`: it has no body (com/wildfire/common/config/validator/ConfigValidator.java:8)
- [ ] `ConfigValidator.hasCodecValidation(0)`: its class isn't translated (it's an interface) (com/wildfire/common/config/validator/ConfigValidator.java:10)

### `ConfigValue`: it's an interface

- [ ] `ConfigValue.validator(0)`: it has no body (com/wildfire/common/config/value/ConfigValue.java:11)
- [ ] `ConfigValue.reset(0)`: it has no body (com/wildfire/common/config/value/ConfigValue.java:13)
- [ ] `ConfigValue.update(1)`: its class isn't translated (it's an interface) (com/wildfire/common/config/value/ConfigValue.java:15)
- [ ] `ConfigValue.update(1)`: its class isn't translated (it's an interface) (com/wildfire/common/config/value/ConfigValue.java:19)
- [ ] `ConfigValue.accept(1)`: its class isn't translated (it's an interface) (com/wildfire/common/config/value/ConfigValue.java:21)

### `KeyBackedConfigValue`: it's generic

- [ ] `KeyBackedConfigValue.KeyBackedConfigValue(2)`: its body couldn't be read: an assert (com/wildfire/common/config/value/KeyBackedConfigValue.java:9)
- [ ] `KeyBackedConfigValue.validator(0)`: its class isn't translated (it's generic) (com/wildfire/common/config/value/KeyBackedConfigValue.java:15)
- [ ] `KeyBackedConfigValue.get(0)`: its class isn't translated (it's generic) (com/wildfire/common/config/value/KeyBackedConfigValue.java:20)
- [ ] `KeyBackedConfigValue.reset(0)`: its class isn't translated (it's generic) (com/wildfire/common/config/value/KeyBackedConfigValue.java:25)
- [ ] `KeyBackedConfigValue.update(1)`: its class isn't translated (it's generic) (com/wildfire/common/config/value/KeyBackedConfigValue.java:36)
- [ ] `KeyBackedConfigValue.toString(0)`: its class isn't translated (it's generic) (com/wildfire/common/config/value/KeyBackedConfigValue.java:46)

### `ArmorStandConfig`: it extends `EntityConfig` (com.wildfire.common.entities)

- [ ] `ArmorStandConfig.CODEC`: it uses Minecraft's `Codec` (com/wildfire/common/entities/armorstands/ArmorStandConfig.java:12)
- [ ] `ArmorStandConfig.ArmorStandConfig(3)`: its class isn't translated (it extends `EntityConfig` (com.wildfire.common.entities)) (com/wildfire/common/entities/armorstands/ArmorStandConfig.java:14)
- [ ] `ArmorStandConfig.createDefault(0)`: it uses ArmorStandConfig, which isn't translated (it extends `EntityConfig` (com.wildfire.common.entities)) (com/wildfire/common/entities/armorstands/ArmorStandConfig.java:18)

### `ArmorStandConfigHolder`: it extends `EntityConfigHolder` (com.wildfire.common.entities)

- [ ] `ArmorStandConfigHolder.ArmorStandConfigHolder(1)`: its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)) (com/wildfire/common/entities/armorstands/ArmorStandConfigHolder.java:17)
- [ ] `ArmorStandConfigHolder.readFromStack(1)`: its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)) (com/wildfire/common/entities/armorstands/ArmorStandConfigHolder.java:21)
- [ ] `ArmorStandConfigHolder.hasJacketLayer(0)`: its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)) (com/wildfire/common/entities/armorstands/ArmorStandConfigHolder.java:38)

### `AbstractAvatarConfigHolder`: it extends `EntityConfigHolder` (com.wildfire.common.entities)

- [ ] `AbstractAvatarConfigHolder.AbstractAvatarConfigHolder(2)`: its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)) (com/wildfire/common/entities/avatars/AbstractAvatarConfigHolder.java:19)
- [ ] `AbstractAvatarConfigHolder.updateFromJson(1)`: its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)) (com/wildfire/common/entities/avatars/AbstractAvatarConfigHolder.java:23)
- [ ] `AbstractAvatarConfigHolder.updateFromPacket(1)`: it has no body (com/wildfire/common/entities/avatars/AbstractAvatarConfigHolder.java:27)
- [ ] `AbstractAvatarConfigHolder.tryPlayHurtSound(1)`: its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)) (com/wildfire/common/entities/avatars/AbstractAvatarConfigHolder.java:29)
- [ ] `AbstractAvatarConfigHolder.getDebugInfo(0)`: its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)) (com/wildfire/common/entities/avatars/AbstractAvatarConfigHolder.java:49)
- [ ] `AbstractAvatarConfigHolder.sounds(0)`: its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)) (com/wildfire/common/entities/avatars/AbstractAvatarConfigHolder.java:57)
- [ ] `AbstractAvatarConfigHolder.showBreastsInArmor(0)`: its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)) (com/wildfire/common/entities/avatars/AbstractAvatarConfigHolder.java:61)

### `MannequinConfigHolder`: it extends `AbstractAvatarConfigHolder`

- [ ] `MannequinConfigHolder.MannequinConfigHolder(1)`: its class isn't translated (it extends `AbstractAvatarConfigHolder`) (com/wildfire/common/entities/avatars/MannequinConfigHolder.java:14)
- [ ] `MannequinConfigHolder.updateFromPacket(1)`: its class isn't translated (it extends `AbstractAvatarConfigHolder`) (com/wildfire/common/entities/avatars/MannequinConfigHolder.java:18)
- [ ] `MannequinConfigHolder.canEdit(1)`: its class isn't translated (it extends `AbstractAvatarConfigHolder`) (com/wildfire/common/entities/avatars/MannequinConfigHolder.java:23)
- [ ] `MannequinConfigHolder.setConfig(1)`: its class isn't translated (it extends `AbstractAvatarConfigHolder`) (com/wildfire/common/entities/avatars/MannequinConfigHolder.java:27)
- [ ] `MannequinConfigHolder.sync(2)`: its class isn't translated (it extends `AbstractAvatarConfigHolder`) (com/wildfire/common/entities/avatars/MannequinConfigHolder.java:32)
- [ ] `MannequinConfigHolder.setConfigAndSync(3)`: its class isn't translated (it extends `AbstractAvatarConfigHolder`) (com/wildfire/common/entities/avatars/MannequinConfigHolder.java:39)

### `BreastDataComponent`: it uses Minecraft's `CustomData`

- [x] `BreastDataComponent.LEGACY_KEY` (com/wildfire/common/entities/BreastDataComponent.java:23)
- [ ] `BreastDataComponent.CODEC`: it uses Minecraft's `Codec` (com/wildfire/common/entities/BreastDataComponent.java:24)
- [ ] `BreastDataComponent.LEGACY_CODEC`: it uses Minecraft's `Codec` (com/wildfire/common/entities/BreastDataComponent.java:30)
- [ ] `BreastDataComponent.OR_LEGACY`: it uses Minecraft's `Codec` (com/wildfire/common/entities/BreastDataComponent.java:41)
- [ ] `BreastDataComponent.BreastDataComponent(5)`: its class isn't translated (it uses Minecraft's `CustomData`) (com/wildfire/common/entities/BreastDataComponent.java:22)
- [ ] `BreastDataComponent.legacy(2)`: its body couldn't be read: expected `)` but found `(` (line 44) (com/wildfire/common/entities/BreastDataComponent.java:43)
- [ ] `BreastDataComponent.fromPlayer(2)`: it uses BreastDataComponent, which isn't translated (it uses Minecraft's `CustomData`) (com/wildfire/common/entities/BreastDataComponent.java:55)
- [ ] `BreastDataComponent.fromComponent(1)`: it uses BreastDataComponent, which isn't translated (it uses Minecraft's `CustomData`) (com/wildfire/common/entities/BreastDataComponent.java:66)
- [ ] `BreastDataComponent.write(1)`: its class isn't translated (it uses Minecraft's `CustomData`) (com/wildfire/common/entities/BreastDataComponent.java:79)
- [ ] `BreastDataComponent.writeToStack(2)`: it uses PlayerConfigHolder, which isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/common/entities/BreastDataComponent.java:93)
- [x] `BreastDataComponent.removeFromStack(1)` in game_side.rs (com/wildfire/common/entities/BreastDataComponent.java:105)
- [ ] `BreastDataComponent.withComponent(1)`: its class isn't translated (it uses Minecraft's `CustomData`) (com/wildfire/common/entities/BreastDataComponent.java:120)
- [ ] `BreastDataComponent.breastSize(0)`: its class isn't translated (it uses Minecraft's `CustomData`) (com/wildfire/common/entities/BreastDataComponent.java:22)
- [ ] `BreastDataComponent.cleavage(0)`: its class isn't translated (it uses Minecraft's `CustomData`) (com/wildfire/common/entities/BreastDataComponent.java:22)
- [ ] `BreastDataComponent.offsets(0)`: its class isn't translated (it uses Minecraft's `CustomData`) (com/wildfire/common/entities/BreastDataComponent.java:22)
- [ ] `BreastDataComponent.jacket(0)`: its class isn't translated (it uses Minecraft's `CustomData`) (com/wildfire/common/entities/BreastDataComponent.java:22)
- [ ] `BreastDataComponent.nbtComponent(0)`: its class isn't translated (it uses Minecraft's `CustomData`) (com/wildfire/common/entities/BreastDataComponent.java:22)

### `BreastState`

- [ ] `BreastState.CODEC`: it uses Minecraft's `Codec` (com/wildfire/common/entities/BreastState.java:8)
- [x] `BreastState.BreastState(3)` (com/wildfire/common/entities/BreastState.java:7)
- [ ] `BreastState.BreastState(1)`: its constructors are overloaded with the same number of parameters (com/wildfire/common/entities/BreastState.java:17)
- [ ] `BreastState.BreastState(1)`: its constructors are overloaded with the same number of parameters (com/wildfire/common/entities/BreastState.java:21)
- [x] `BreastState.breastSize(0)` (com/wildfire/common/entities/BreastState.java:7)
- [x] `BreastState.cleavage(0)` (com/wildfire/common/entities/BreastState.java:7)
- [x] `BreastState.offsets(0)` (com/wildfire/common/entities/BreastState.java:7)

### `EntityConfig`: it uses ConfigValue, which isn't translated (it's an interface)

- [ ] `EntityConfig.GENDER`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/common/entities/EntityConfig.java:12)
- [ ] `EntityConfig.codecGroup(1)`: it's generic (com/wildfire/common/entities/EntityConfig.java:17)
- [ ] `EntityConfig.EntityConfig(3)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/common/entities/EntityConfig.java:25)

### `EntityConfigHolder`: it's generic

- [ ] `EntityConfigHolder.EntityConfigHolder(2)`: its class isn't translated (it's generic) (com/wildfire/common/entities/EntityConfigHolder.java:20)
- [ ] `EntityConfigHolder.config(0)`: its class isn't translated (it's generic) (com/wildfire/common/entities/EntityConfigHolder.java:26)
- [ ] `EntityConfigHolder.breastPhysics(0)`: its class isn't translated (it's generic) (com/wildfire/common/entities/EntityConfigHolder.java:30)
- [ ] `EntityConfigHolder.getDebugInfo(0)`: its class isn't translated (it's generic) (com/wildfire/common/entities/EntityConfigHolder.java:34)
- [ ] `EntityConfigHolder.toString(0)`: its class isn't translated (it's generic) (com/wildfire/common/entities/EntityConfigHolder.java:51)
- [ ] `EntityConfigHolder.gender(0)`: its class isn't translated (it's generic) (com/wildfire/common/entities/EntityConfigHolder.java:56)
- [ ] `EntityConfigHolder.breasts(0)`: its class isn't translated (it's generic) (com/wildfire/common/entities/EntityConfigHolder.java:60)
- [ ] `EntityConfigHolder.uvs(0)`: its class isn't translated (it's generic) (com/wildfire/common/entities/EntityConfigHolder.java:64)

### `PlayerConfigHolder`: it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)

- [ ] `PlayerConfigHolder.PlayerConfigHolder(1)`: its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/common/entities/players/PlayerConfigHolder.java:28)
- [ ] `PlayerConfigHolder.getSyncStatus(0)`: its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/common/entities/players/PlayerConfigHolder.java:34)
- [ ] `PlayerConfigHolder.attemptCloudSync(0)`: its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/common/entities/players/PlayerConfigHolder.java:38)
- [ ] `PlayerConfigHolder.hasLocalConfig(0)`: its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/common/entities/players/PlayerConfigHolder.java:63)
- [ ] `PlayerConfigHolder.loadFromDisk(1)`: its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/common/entities/players/PlayerConfigHolder.java:67)
- [ ] `PlayerConfigHolder.save(0)`: its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/common/entities/players/PlayerConfigHolder.java:75)
- [ ] `PlayerConfigHolder.toJson(0)`: its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/common/entities/players/PlayerConfigHolder.java:81)
- [ ] `PlayerConfigHolder.updateFromJson(1)`: its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/common/entities/players/PlayerConfigHolder.java:85)
- [ ] `PlayerConfigHolder.updateFromPacket(1)`: its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/common/entities/players/PlayerConfigHolder.java:91)
- [ ] `PlayerConfigHolder.getDebugInfo(0)`: its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)) (com/wildfire/common/entities/players/PlayerConfigHolder.java:97)

### `SyncStatus`


### `Sounds`: it uses ConfigValue, which isn't translated (it's an interface)

- [ ] `Sounds.HURT_SOUNDS`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/common/entities/Sounds.java:13)
- [ ] `Sounds.VOICE_PITCH`: it uses `ConfigKey` (com.wildfire.common.config.value) (com/wildfire/common/entities/Sounds.java:14)
- [ ] `Sounds.CODEC`: it uses Minecraft's `Codec` (com/wildfire/common/entities/Sounds.java:15)
- [ ] `Sounds.LEGACY_CODEC`: it uses Minecraft's `MapCodec` (com/wildfire/common/entities/Sounds.java:22)
- [ ] `Sounds.CODEC_OR_LEGACY`: it uses Minecraft's `MapCodec` (com/wildfire/common/entities/Sounds.java:29)
- [ ] `Sounds.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/common/entities/Sounds.java:30)
- [ ] `Sounds.Sounds(2)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/common/entities/Sounds.java:34)
- [ ] `Sounds.hurt(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/common/entities/Sounds.java:12)
- [ ] `Sounds.voicePitch(0)`: its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)) (com/wildfire/common/entities/Sounds.java:12)

### `LoaderAgnostics`: it's an interface

- [ ] `LoaderAgnostics.name(0)`: it has no body (com/wildfire/common/LoaderAgnostics.java:11)
- [ ] `LoaderAgnostics.getLoaderVersion(0)`: it has no body (com/wildfire/common/LoaderAgnostics.java:13)
- [ ] `LoaderAgnostics.getConfigDir(0)`: it has no body (com/wildfire/common/LoaderAgnostics.java:15)
- [ ] `LoaderAgnostics.isDevelopmentEnv(0)`: it has no body (com/wildfire/common/LoaderAgnostics.java:17)
- [ ] `LoaderAgnostics.getModVersion(1)`: it has no body (com/wildfire/common/LoaderAgnostics.java:19)
- [ ] `LoaderAgnostics.onClient(0)`: it has no body (com/wildfire/common/LoaderAgnostics.java:21)
- [ ] `LoaderAgnostics.readFromMannequin(1)`: it has no body (com/wildfire/common/LoaderAgnostics.java:23)
- [ ] `LoaderAgnostics.writeToMannequin(2)`: it has no body (com/wildfire/common/LoaderAgnostics.java:25)
- [ ] `ArmorStandMixin`: a Mixin class: its handlers are the injections, in the bundle's helpers (com/wildfire/common/LoaderAgnostics.java:17)

### `AbstractHelloConfigurationTask`: it implements Minecraft's `ConfigurationTask`

- [x] `AbstractHelloConfigurationTask.ID` (com/wildfire/common/networking/packets/hello/AbstractHelloConfigurationTask.java:10)
- [ ] `AbstractHelloConfigurationTask.TYPE`: it uses Minecraft's `Type` (com/wildfire/common/networking/packets/hello/AbstractHelloConfigurationTask.java:11)
- [ ] `AbstractHelloConfigurationTask.createPacket(0)`: its class isn't translated (it implements Minecraft's `ConfigurationTask`) (com/wildfire/common/networking/packets/hello/AbstractHelloConfigurationTask.java:13)
- [ ] `AbstractHelloConfigurationTask.type(0)`: its class isn't translated (it implements Minecraft's `ConfigurationTask`) (com/wildfire/common/networking/packets/hello/AbstractHelloConfigurationTask.java:18)

### `ClientboundSyncHelloPacket`: it implements `SyncHelloPacket`

- [ ] `ClientboundSyncHelloPacket.TYPE`: it uses Minecraft's `Type` (com/wildfire/common/networking/packets/hello/ClientboundSyncHelloPacket.java:16)
- [ ] `ClientboundSyncHelloPacket.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/common/networking/packets/hello/ClientboundSyncHelloPacket.java:17)
- [ ] `ClientboundSyncHelloPacket.ClientboundSyncHelloPacket(1)`: its class isn't translated (it implements `SyncHelloPacket`) (com/wildfire/common/networking/packets/hello/ClientboundSyncHelloPacket.java:21)
- [ ] `ClientboundSyncHelloPacket.ClientboundSyncHelloPacket(0)`: its class isn't translated (it implements `SyncHelloPacket`) (com/wildfire/common/networking/packets/hello/ClientboundSyncHelloPacket.java:25)
- [ ] `ClientboundSyncHelloPacket.type(0)`: its class isn't translated (it implements `SyncHelloPacket`) (com/wildfire/common/networking/packets/hello/ClientboundSyncHelloPacket.java:29)
- [ ] `ClientboundSyncHelloPacket.handle(2)`: its class isn't translated (it implements `SyncHelloPacket`) (com/wildfire/common/networking/packets/hello/ClientboundSyncHelloPacket.java:33)
- [ ] `ClientboundSyncHelloPacket.version(0)`: its class isn't translated (it implements `SyncHelloPacket`) (com/wildfire/common/networking/packets/hello/ClientboundSyncHelloPacket.java:15)

### `ServerboundSyncHelloPacket`: it implements `SyncHelloPacket`

- [ ] `ServerboundSyncHelloPacket.TYPE`: it uses Minecraft's `Type` (com/wildfire/common/networking/packets/hello/ServerboundSyncHelloPacket.java:13)
- [ ] `ServerboundSyncHelloPacket.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/common/networking/packets/hello/ServerboundSyncHelloPacket.java:14)
- [ ] `ServerboundSyncHelloPacket.ServerboundSyncHelloPacket(1)`: its class isn't translated (it implements `SyncHelloPacket`) (com/wildfire/common/networking/packets/hello/ServerboundSyncHelloPacket.java:12)
- [ ] `ServerboundSyncHelloPacket.ServerboundSyncHelloPacket(0)`: its class isn't translated (it implements `SyncHelloPacket`) (com/wildfire/common/networking/packets/hello/ServerboundSyncHelloPacket.java:17)
- [ ] `ServerboundSyncHelloPacket.type(0)`: its class isn't translated (it implements `SyncHelloPacket`) (com/wildfire/common/networking/packets/hello/ServerboundSyncHelloPacket.java:21)
- [ ] `ServerboundSyncHelloPacket.handle(1)`: its class isn't translated (it implements `SyncHelloPacket`) (com/wildfire/common/networking/packets/hello/ServerboundSyncHelloPacket.java:25)
- [ ] `ServerboundSyncHelloPacket.version(0)`: its class isn't translated (it implements `SyncHelloPacket`) (com/wildfire/common/networking/packets/hello/ServerboundSyncHelloPacket.java:12)

### `SyncHelloPacket`: it's an interface


### `ClientboundEditMannequinPacket`: it implements Minecraft's `CustomPacketPayload`

- [ ] `ClientboundEditMannequinPacket.TYPE`: it uses Minecraft's `Type` (com/wildfire/common/networking/packets/mannequins/ClientboundEditMannequinPacket.java:19)
- [ ] `ClientboundEditMannequinPacket.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/common/networking/packets/mannequins/ClientboundEditMannequinPacket.java:20)
- [ ] `ClientboundEditMannequinPacket.ClientboundEditMannequinPacket(2)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ClientboundEditMannequinPacket.java:18)
- [ ] `ClientboundEditMannequinPacket.ClientboundEditMannequinPacket(1)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ClientboundEditMannequinPacket.java:28)
- [ ] `ClientboundEditMannequinPacket.type(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ClientboundEditMannequinPacket.java:33)
- [ ] `ClientboundEditMannequinPacket.handle(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ClientboundEditMannequinPacket.java:37)
- [ ] `ClientboundEditMannequinPacket.uuid(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ClientboundEditMannequinPacket.java:18)
- [ ] `ClientboundEditMannequinPacket.config(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ClientboundEditMannequinPacket.java:18)

### `ClientboundMannequinDataPacket`: it implements Minecraft's `CustomPacketPayload`

- [ ] `ClientboundMannequinDataPacket.TYPE`: it uses Minecraft's `Type` (com/wildfire/common/networking/packets/mannequins/ClientboundMannequinDataPacket.java:15)
- [ ] `ClientboundMannequinDataPacket.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/common/networking/packets/mannequins/ClientboundMannequinDataPacket.java:16)
- [ ] `ClientboundMannequinDataPacket.ClientboundMannequinDataPacket(2)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ClientboundMannequinDataPacket.java:14)
- [ ] `ClientboundMannequinDataPacket.ClientboundMannequinDataPacket(1)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ClientboundMannequinDataPacket.java:24)
- [ ] `ClientboundMannequinDataPacket.type(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ClientboundMannequinDataPacket.java:28)
- [ ] `ClientboundMannequinDataPacket.handle(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ClientboundMannequinDataPacket.java:32)
- [ ] `ClientboundMannequinDataPacket.uuid(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ClientboundMannequinDataPacket.java:14)
- [ ] `ClientboundMannequinDataPacket.config(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ClientboundMannequinDataPacket.java:14)

### `ServerboundMannequinDataPacket`: it implements Minecraft's `CustomPacketPayload`

- [ ] `ServerboundMannequinDataPacket.TYPE`: it uses Minecraft's `Type` (com/wildfire/common/networking/packets/mannequins/ServerboundMannequinDataPacket.java:19)
- [ ] `ServerboundMannequinDataPacket.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/common/networking/packets/mannequins/ServerboundMannequinDataPacket.java:20)
- [ ] `ServerboundMannequinDataPacket.ServerboundMannequinDataPacket(2)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ServerboundMannequinDataPacket.java:18)
- [ ] `ServerboundMannequinDataPacket.ServerboundMannequinDataPacket(1)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ServerboundMannequinDataPacket.java:28)
- [ ] `ServerboundMannequinDataPacket.type(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ServerboundMannequinDataPacket.java:32)
- [ ] `ServerboundMannequinDataPacket.handle(1)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ServerboundMannequinDataPacket.java:36)
- [ ] `ServerboundMannequinDataPacket.uuid(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ServerboundMannequinDataPacket.java:18)
- [ ] `ServerboundMannequinDataPacket.config(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/mannequins/ServerboundMannequinDataPacket.java:18)

### `ClientboundSyncPacket`: it implements Minecraft's `CustomPacketPayload`

- [ ] `ClientboundSyncPacket.TYPE`: it uses Minecraft's `Type` (com/wildfire/common/networking/packets/sync/ClientboundSyncPacket.java:16)
- [ ] `ClientboundSyncPacket.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/common/networking/packets/sync/ClientboundSyncPacket.java:17)
- [ ] `ClientboundSyncPacket.ClientboundSyncPacket(2)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/sync/ClientboundSyncPacket.java:15)
- [ ] `ClientboundSyncPacket.ClientboundSyncPacket(1)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/sync/ClientboundSyncPacket.java:21)
- [ ] `ClientboundSyncPacket.type(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/sync/ClientboundSyncPacket.java:25)
- [ ] `ClientboundSyncPacket.handle(1)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/sync/ClientboundSyncPacket.java:29)
- [ ] `ClientboundSyncPacket.uuid(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/sync/ClientboundSyncPacket.java:15)
- [ ] `ClientboundSyncPacket.config(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/sync/ClientboundSyncPacket.java:15)

### `ServerboundSyncPacket`: it implements Minecraft's `CustomPacketPayload`

- [ ] `ServerboundSyncPacket.TYPE`: it uses Minecraft's `Type` (com/wildfire/common/networking/packets/sync/ServerboundSyncPacket.java:15)
- [ ] `ServerboundSyncPacket.STREAM_CODEC`: it uses Minecraft's `StreamCodec` (com/wildfire/common/networking/packets/sync/ServerboundSyncPacket.java:16)
- [ ] `ServerboundSyncPacket.ServerboundSyncPacket(1)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/sync/ServerboundSyncPacket.java:19)
- [ ] `ServerboundSyncPacket.type(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/sync/ServerboundSyncPacket.java:23)
- [ ] `ServerboundSyncPacket.handle(1)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/sync/ServerboundSyncPacket.java:27)
- [ ] `ServerboundSyncPacket.config(0)`: its class isn't translated (it implements Minecraft's `CustomPacketPayload`) (com/wildfire/common/networking/packets/sync/ServerboundSyncPacket.java:14)

### `WildfireNetworking`: it's an interface

- [ ] `WildfireNetworking.canSendToPlayer(2)`: it has no body (com/wildfire/common/networking/WildfireNetworking.java:14)
- [ ] `WildfireNetworking.canSendToServer(2)`: it has no body (com/wildfire/common/networking/WildfireNetworking.java:16)
- [ ] `WildfireNetworking.versionMatches(1)`: it has no body (com/wildfire/common/networking/WildfireNetworking.java:18)
- [ ] `WildfireNetworking.sendToClient(2)`: it has no body (com/wildfire/common/networking/WildfireNetworking.java:20)
- [ ] `WildfireNetworking.sendToServer(1)`: it has no body (com/wildfire/common/networking/WildfireNetworking.java:22)
- [ ] `WildfireNetworking.playersTracking(1)`: it has no body (com/wildfire/common/networking/WildfireNetworking.java:24)

### `WildfireSync`

- [ ] `WildfireSync.MARKER`: it uses `Marker` (org.slf4j) (com/wildfire/common/networking/WildfireSync.java:22)
- [x] `WildfireSync.WildfireSync(0)` (com/wildfire/common/networking/WildfireSync.java:24)
- [ ] `WildfireSync.sendToAllClients(3)`: it uses Minecraft's `Avatar` (com/wildfire/common/networking/WildfireSync.java:28)
- [ ] `WildfireSync.sendToAllClients(2)`: it uses Minecraft's `Avatar` (com/wildfire/common/networking/WildfireSync.java:44)
- [ ] `WildfireSync.sendToClient(2)`: it uses Minecraft's `ServerPlayer` (com/wildfire/common/networking/WildfireSync.java:48)
- [ ] `WildfireSync.sendToServer(2)`: it uses Minecraft's `Connection` (com/wildfire/common/networking/WildfireSync.java:55)
- [ ] `WildfireSync.clientboundSyncType(1)`: its body couldn't be read: expected `:` but found `var3` (line 67) (com/wildfire/common/networking/WildfireSync.java:65)
- [ ] `WildfireSync.clientboundSyncPacket(1)`: its body couldn't be read: expected `:` but found `conf` (line 75) (com/wildfire/common/networking/WildfireSync.java:73)
- [ ] `WildfireSync.serverboundSyncType(1)`: its body couldn't be read: expected `:` but found `var3` (line 83) (com/wildfire/common/networking/WildfireSync.java:81)
- [ ] `WildfireSync.serverboundSyncPacket(1)`: its body couldn't be read: expected `:` but found `conf` (line 91) (com/wildfire/common/networking/WildfireSync.java:89)

### `WildfireEventHandler`

- [x] `WildfireEventHandler.WildfireEventHandler(0)` (com/wildfire/common/WildfireEventHandler.java:14)
- [ ] `WildfireEventHandler.playerDisconnected(1)`: it calls WildfireServerAPI.players, which isn't translated (com/wildfire/common/WildfireEventHandler.java:18)
- [ ] `WildfireEventHandler.onBeginTracking(2)`: it uses Minecraft's `Entity` (com/wildfire/common/WildfireEventHandler.java:22)
- [ ] `WildfireEventHandler.onEntityLoad(1)`: it uses Minecraft's `Entity` (com/wildfire/common/WildfireEventHandler.java:28)

### `WildfireGender`

- [x] `WildfireGender.LOGGER` (com/wildfire/common/WildfireGender.java:12)
- [ ] `WildfireGender.COMMAND_PREFIX`: it uses Minecraft's `Component` (com/wildfire/common/WildfireGender.java:13)
- [ ] `WildfireGender.getModVersion(0)`: unknown static LoaderAgnostics.INSTANCE (com/wildfire/common/WildfireGender.java:20)
- [x] `WildfireGender.id(1)` (com/wildfire/common/WildfireGender.java:24)
- [ ] `WildfireGender.clientBoundPacket(1)`: it's generic (com/wildfire/common/WildfireGender.java:28)
- [ ] `WildfireGender.serverBoundPacket(1)`: it's generic (com/wildfire/common/WildfireGender.java:32)
- [ ] `WildfireGender.packet(1)`: it's generic (com/wildfire/common/WildfireGender.java:36)

### `WildfireHelper`

- [x] `WildfireHelper.LOGGER` (com/wildfire/common/WildfireHelper.java:21)
- [ ] `WildfireHelper.SERVICE_CL`: it uses `ClassLoader` (com/wildfire/common/WildfireHelper.java:23)
- [x] `WildfireHelper.WildfireHelper(0)` (com/wildfire/common/WildfireHelper.java:25)
- [x] `WildfireHelper.round(2)` (com/wildfire/common/WildfireHelper.java:29)
- [ ] `WildfireHelper.toFormattedPercent(1)`: it uses Minecraft's `ItemAttributeModifiers`.ATTRIBUTE_MODIFIER_FORMAT (com/wildfire/common/WildfireHelper.java:34)
- [x] `WildfireHelper.snapToStep(2)` (com/wildfire/common/WildfireHelper.java:38)
- [ ] `WildfireHelper.withAlternative(2)`: it's generic (com/wildfire/common/WildfireHelper.java:42)
- [ ] `WildfireHelper.validatedVector(3)`: it uses Minecraft's `Codec` (com/wildfire/common/WildfireHelper.java:46)
- [ ] `WildfireHelper.getService(1)`: it's generic (com/wildfire/common/WildfireHelper.java:82)
- [ ] `WildfireHelper.getOptionalService(1)`: it's generic (com/wildfire/common/WildfireHelper.java:95)

### `WildfireLang`: its constants carry values

- [ ] `WildfireLang.WildfireLang(3)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:203)
- [ ] `WildfireLang.WildfireLang(2)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:213)
- [ ] `WildfireLang.WildfireLang(1)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:217)
- [ ] `WildfireLang.getFallback(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:221)
- [ ] `WildfireLang.getTranslationKey(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:225)
- [ ] `WildfireLang.translateColored(1)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:229)
- [ ] `WildfireLang.translateColored(2)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:233)
- [ ] `WildfireLang.translate(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:237)
- [ ] `WildfireLang.translate(1)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:241)
- [ ] `WildfireLang.line(1)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:248)
- [ ] `WildfireLang.translateShort(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:252)
- [ ] `WildfireLang.translateDescription(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:256)
- [ ] `WildfireLang.simpleCommandException(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:260)
- [ ] `WildfireLang.dynamicCommandException(0)`: its class isn't translated (its constants carry values) (com/wildfire/common/WildfireLang.java:264)
- [ ] `WildfireLang.parse(1)`: its body couldn't be read: expected `:` but found `nameable` (line 271) (com/wildfire/common/WildfireLang.java:269)

### `ModMenuIntegration`: it implements `ModMenuApi` (com.terraformersmc.modmenu.api)

- [ ] `ModMenuIntegration.getModConfigScreenFactory(0)`: done another way in Horizon: the mod's page in Options > Mods (its settings buttons) (com/wildfire/fabric/client/compat/ModMenuIntegration.java:17)

### `ModMenuIntegration.NotInWorldScreen`: it extends Minecraft's `ConfirmScreen`

- [ ] `ModMenuIntegration.NotInWorldScreen.NotInWorldScreen(2)`: its class isn't translated (it extends Minecraft's `ConfirmScreen`) (com/wildfire/fabric/client/compat/ModMenuIntegration.java:28)
- [ ] `ModMenuIntegration.NotInWorldScreen.addButtons(1)`: its class isn't translated (it extends Minecraft's `ConfirmScreen`) (com/wildfire/fabric/client/compat/ModMenuIntegration.java:33)
- [ ] `ModMenuIntegration.NotInWorldScreen.onClose(0)`: its class isn't translated (it extends Minecraft's `ConfirmScreen`) (com/wildfire/fabric/client/compat/ModMenuIntegration.java:37)

### `FabricClientCommandHelper`: it implements `ClientCommandHelper` (com.wildfire.client.command)

- [ ] `FabricClientCommandHelper.literal(1)`: its class isn't translated (it implements `ClientCommandHelper` (com.wildfire.client.command)) (com/wildfire/fabric/client/FabricClientCommandHelper.java:15)
- [ ] `FabricClientCommandHelper.argument(2)`: it's generic (com/wildfire/fabric/client/FabricClientCommandHelper.java:20)
- [ ] `FabricClientCommandHelper.sendSystemMessage(2)`: its class isn't translated (it implements `ClientCommandHelper` (com.wildfire.client.command)) (com/wildfire/fabric/client/FabricClientCommandHelper.java:25)
- [ ] `FabricClientCommandHelper.sendFailure(2)`: its class isn't translated (it implements `ClientCommandHelper` (com.wildfire.client.command)) (com/wildfire/fabric/client/FabricClientCommandHelper.java:29)
- [ ] `FabricClientCommandHelper.getLevel(1)`: its class isn't translated (it implements `ClientCommandHelper` (com.wildfire.client.command)) (com/wildfire/fabric/client/FabricClientCommandHelper.java:33)
- [ ] `FabricClientCommandHelper.getPlayer(1)`: its class isn't translated (it implements `ClientCommandHelper` (com.wildfire.client.command)) (com/wildfire/fabric/client/FabricClientCommandHelper.java:37)
- [ ] `FabricClientCommandHelper.getMinecraft(1)`: its class isn't translated (it implements `ClientCommandHelper` (com.wildfire.client.command)) (com/wildfire/fabric/client/FabricClientCommandHelper.java:41)

### `FabricClientHelper`: it implements `ClientHelper` (com.wildfire.client)

- [ ] `FabricClientHelper.STATE`: it uses Fabric's `RenderStateDataKey` (com/wildfire/fabric/client/FabricClientHelper.java:16)
- [ ] `FabricClientHelper.FEMALE_HURT`: it uses Minecraft's `Holder` (com/wildfire/fabric/client/FabricClientHelper.java:17)
- [ ] `FabricClientHelper.registerSounds(0)`: it uses Minecraft's `SoundEvent` (com/wildfire/fabric/client/FabricClientHelper.java:19)
- [ ] `FabricClientHelper.femaleHurt(0)`: its class isn't translated (it implements `ClientHelper` (com.wildfire.client)) (com/wildfire/fabric/client/FabricClientHelper.java:24)
- [ ] `FabricClientHelper.getRenderState(1)`: its class isn't translated (it implements `ClientHelper` (com.wildfire.client)) (com/wildfire/fabric/client/FabricClientHelper.java:29)

### `FabricKeyBindings`: it implements `WildfireKeyBindings` (com.wildfire.client)

- [ ] `FabricKeyBindings.category(0)`: its class isn't translated (it implements `WildfireKeyBindings` (com.wildfire.client)) (com/wildfire/fabric/client/FabricKeyBindings.java:12)
- [ ] `FabricKeyBindings.configKey(0)`: its class isn't translated (it implements `WildfireKeyBindings` (com.wildfire.client)) (com/wildfire/fabric/client/FabricKeyBindings.java:17)
- [ ] `FabricKeyBindings.toggleKey(0)`: its class isn't translated (it implements `WildfireKeyBindings` (com.wildfire.client)) (com/wildfire/fabric/client/FabricKeyBindings.java:22)
- [ ] `SessionServiceAccessor`: a Mixin class: its handlers are the injections, in the bundle's helpers (com/wildfire/fabric/client/FabricKeyBindings.java:9)
- [ ] `AvatarRendererMixin`: a Mixin class: its handlers are the injections, in the bundle's helpers (com/wildfire/fabric/client/FabricKeyBindings.java:25)
- [ ] `EntityRendererMixin`: a Mixin class: its handlers are the injections, in the bundle's helpers (com/wildfire/fabric/client/FabricKeyBindings.java:19)
- [ ] `ItemStackMixin`: a Mixin class: its handlers are the injections, in the bundle's helpers (com/wildfire/fabric/client/FabricKeyBindings.java:24)
- [ ] `LivingEntityMixin`: a Mixin class: its handlers are the injections, in the bundle's helpers (com/wildfire/fabric/client/FabricKeyBindings.java:11)

### `WildfireGenderClientFabric`: it implements Fabric's `ClientModInitializer`

- [ ] `WildfireGenderClientFabric.onInitializeClient(0)`: its class isn't translated (it implements Fabric's `ClientModInitializer`) (com/wildfire/fabric/client/WildfireGenderClientFabric.java:40)
- [ ] `WildfireGenderClientFabric.registerDebugEntry(1)`: its class isn't translated (it implements Fabric's `ClientModInitializer`) (com/wildfire/fabric/client/WildfireGenderClientFabric.java:60)
- [ ] `WildfireGenderClientFabric.registerKeybindings(0)`: its class isn't translated (it implements Fabric's `ClientModInitializer`) (com/wildfire/fabric/client/WildfireGenderClientFabric.java:64)
- [ ] `WildfireGenderClientFabric.registerClientEvents(0)`: its class isn't translated (it implements Fabric's `ClientModInitializer`) (com/wildfire/fabric/client/WildfireGenderClientFabric.java:69)
- [ ] `WildfireGenderClientFabric.registerRenderLayers(4)`: its class isn't translated (it implements Fabric's `ClientModInitializer`) (com/wildfire/fabric/client/WildfireGenderClientFabric.java:79)

### `FabricServerCommandHelper`: it implements `ServerCommandHelper` (com.wildfire.common.command)

- [ ] `FabricServerCommandHelper.literal(1)`: its class isn't translated (it implements `ServerCommandHelper` (com.wildfire.common.command)) (com/wildfire/fabric/common/FabricServerCommandHelper.java:14)
- [ ] `FabricServerCommandHelper.argument(2)`: it's generic (com/wildfire/fabric/common/FabricServerCommandHelper.java:19)
- [ ] `FabricServerCommandHelper.getPlayer(1)`: its class isn't translated (it implements `ServerCommandHelper` (com.wildfire.common.command)) (com/wildfire/fabric/common/FabricServerCommandHelper.java:24)
- [ ] `FabricServerCommandHelper.sendSystemMessage(2)`: its class isn't translated (it implements `ServerCommandHelper` (com.wildfire.common.command)) (com/wildfire/fabric/common/FabricServerCommandHelper.java:29)
- [ ] `FabricServerCommandHelper.sendFailure(2)`: its class isn't translated (it implements `ServerCommandHelper` (com.wildfire.common.command)) (com/wildfire/fabric/common/FabricServerCommandHelper.java:33)

### `LoaderAgnosticsFabric`: it implements `LoaderAgnostics` (com.wildfire.common)

- [ ] `LoaderAgnosticsFabric.name(0)`: its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)) (com/wildfire/fabric/common/LoaderAgnosticsFabric.java:13)
- [ ] `LoaderAgnosticsFabric.getLoaderVersion(0)`: its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)) (com/wildfire/fabric/common/LoaderAgnosticsFabric.java:18)
- [ ] `LoaderAgnosticsFabric.getConfigDir(0)`: its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)) (com/wildfire/fabric/common/LoaderAgnosticsFabric.java:23)
- [ ] `LoaderAgnosticsFabric.isDevelopmentEnv(0)`: its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)) (com/wildfire/fabric/common/LoaderAgnosticsFabric.java:28)
- [ ] `LoaderAgnosticsFabric.getModVersion(1)`: its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)) (com/wildfire/fabric/common/LoaderAgnosticsFabric.java:33)
- [ ] `LoaderAgnosticsFabric.onClient(0)`: its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)) (com/wildfire/fabric/common/LoaderAgnosticsFabric.java:39)
- [ ] `LoaderAgnosticsFabric.readFromMannequin(1)`: its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)) (com/wildfire/fabric/common/LoaderAgnosticsFabric.java:44)
- [ ] `LoaderAgnosticsFabric.writeToMannequin(2)`: its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)) (com/wildfire/fabric/common/LoaderAgnosticsFabric.java:49)

### `FabricNetworking`: it implements `WildfireNetworking` (com.wildfire.common.networking)

- [ ] `FabricNetworking.VERSION`: it uses Fabric's `Key` (com/wildfire/fabric/common/networking/FabricNetworking.java:18)
- [ ] `FabricNetworking.canSendToPlayer(2)`: its class isn't translated (it implements `WildfireNetworking` (com.wildfire.common.networking)) (com/wildfire/fabric/common/networking/FabricNetworking.java:20)
- [ ] `FabricNetworking.canSendToServer(2)`: its class isn't translated (it implements `WildfireNetworking` (com.wildfire.common.networking)) (com/wildfire/fabric/common/networking/FabricNetworking.java:25)
- [ ] `FabricNetworking.versionMatches(1)`: its class isn't translated (it implements `WildfireNetworking` (com.wildfire.common.networking)) (com/wildfire/fabric/common/networking/FabricNetworking.java:30)
- [ ] `FabricNetworking.sendToClient(2)`: its class isn't translated (it implements `WildfireNetworking` (com.wildfire.common.networking)) (com/wildfire/fabric/common/networking/FabricNetworking.java:36)
- [ ] `FabricNetworking.sendToServer(1)`: its class isn't translated (it implements `WildfireNetworking` (com.wildfire.common.networking)) (com/wildfire/fabric/common/networking/FabricNetworking.java:41)
- [ ] `FabricNetworking.playersTracking(1)`: its class isn't translated (it implements `WildfireNetworking` (com.wildfire.common.networking)) (com/wildfire/fabric/common/networking/FabricNetworking.java:46)

### `FabricSync`

- [ ] `FabricSync.register(0)`: it calls FabricSync.registerConfig, which isn't translated (com/wildfire/fabric/common/networking/FabricSync.java:32)
- [ ] `FabricSync.registerClient(0)`: it uses Fabric's `ClientConfigurationConnectionEvents`.INIT (com/wildfire/fabric/common/networking/FabricSync.java:71)
- [ ] `FabricSync.registerPlay(2)`: it's generic (com/wildfire/fabric/common/networking/FabricSync.java:100)
- [ ] `FabricSync.registerConfig(2)`: it's generic (com/wildfire/fabric/common/networking/FabricSync.java:105)

### `HelloConfigurationTask`: it extends `AbstractHelloConfigurationTask` (com.wildfire.common.networking.packets.hello)

- [ ] `HelloConfigurationTask.start(1)`: its class isn't translated (it extends `AbstractHelloConfigurationTask` (com.wildfire.common.networking.packets.hello)) (com/wildfire/fabric/common/networking/HelloConfigurationTask.java:9)

### `WildfireGenderFabric`: it implements Fabric's `ModInitializer`

- [ ] `WildfireGenderFabric.AVATAR_ATTACHMENT`: it uses Fabric's `AttachmentType` (com/wildfire/fabric/common/WildfireGenderFabric.java:19)
- [ ] `WildfireGenderFabric.onInitialize(0)`: its class isn't translated (it implements Fabric's `ModInitializer`) (com/wildfire/fabric/common/WildfireGenderFabric.java:23)
