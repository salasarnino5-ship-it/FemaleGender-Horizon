// Not ported yet: the Java @Inject(TAIL) on EntityRenderer.createRenderState (EntityRendererMixin.captureEntityRenderState).
// Why it's off: No Horizon function mapped for EntityRenderer.createRenderState (run `match`, or map it in a --mappings file).
// horizon-mixins kind: RETURN
// Note: Horizon has no TAIL: RETURN runs at every exit, early ones too.
// Note: No Horizon function known for EntityRenderer.createRenderState: run `match`.
//
// Game calls the Java code makes here, and what they are in Horizon:
//   EntityRenderer.createRenderState -> (not mapped yet)
//   HumanoidRenderState.setData -> (not mapped yet)
//
// Decompiled Java, com/wildfire/fabric/client/mixins/EntityRendererMixin.java:20:
// | @Inject(method = "createRenderState(Lnet/minecraft/world/entity/Entity;F)Lnet/minecraft/client/renderer/entity/state/EntityRenderState;", at = @At("TAIL"))
// | public void captureEntityRenderState(
// |    Entity entity, float partialTicks, CallbackInfoReturnable<? extends EntityRenderState> ci, @Local(name = "state") EntityRenderState state
// | ) {
// |    if (entity instanceof LivingEntity livingEntity && state instanceof HumanoidRenderState humanoidState) {
// |       EntityConfigHolder<?> config = WildfireClientAPI.getConfig(livingEntity);
// |       if (config != null) {
// |          humanoidState.setData(FabricClientHelper.STATE, new GenderRenderState(config, livingEntity, humanoidState, partialTicks));
// |       }
// |    }
// | }
