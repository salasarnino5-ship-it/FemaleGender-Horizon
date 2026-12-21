// Not ported yet: the Java @Inject(TAIL) on LivingEntity.tick (LivingEntityMixin.onTick).
// Why it's off: No Horizon function mapped for LivingEntity.tick (run `match`, or map it in a --mappings file).
// horizon-mixins kind: RETURN
// Note: Horizon has no TAIL: RETURN runs at every exit, early ones too.
// Note: No Horizon function known for LivingEntity.tick: run `match`.
//
// Game calls the Java code makes here, and what they are in Horizon:
//   LivingEntity.level -> (not mapped yet)
//   LivingEntity.tick -> (not mapped yet)
//   Level.isClientSide -> (not mapped yet)
//
// Decompiled Java, com/wildfire/fabric/client/mixins/LivingEntityMixin.java:12:
// | @Inject(method = "tick", at = @At("TAIL"))
// | public void onTick(CallbackInfo ci) {
// |    LivingEntity self = (LivingEntity)this;
// |    if (self.level().isClientSide()) {
// |       WildfireClientEventHandler.onEntityTick(self);
// |    }
// | }
