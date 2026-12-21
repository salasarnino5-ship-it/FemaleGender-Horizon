// Not ported yet: the Java @Accessor on MinecraftServicesSessionService.discoveryService (SessionServiceAccessor.getDiscoveryService).
// Why it's off: No Horizon function mapped for MinecraftServicesSessionService.discoveryService (run `match`, or map it in a --mappings file).
// horizon-mixins kind: GET
// Note: A [[bridge]] GET (SET for a setter) on the Rust struct's field.
// Note: No Horizon function known for MinecraftServicesSessionService.discoveryService: run `match`.
//
// Game calls the Java code makes here, and what they are in Horizon:
//   MinecraftServicesSessionService.discoveryService -> (not mapped yet)
//
// Decompiled Java, com/wildfire/fabric/client/mixins/accessors/SessionServiceAccessor.java:10:
// | @Accessor
// | MinecraftServicesDiscoveryService getDiscoveryService();
