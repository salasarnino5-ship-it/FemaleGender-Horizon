// Not ported yet: the Java @Inject(INVOKE) on AvatarRenderer.submitNameDisplay (AvatarRendererMixin.renderNametag).
// Why it's off: No Horizon function mapped for AvatarRenderer.submitNameDisplay (run `match`, or map it in a --mappings file).
// horizon-mixins kind: AFTER_CALL
// Note: No Horizon function known for AvatarRenderer.submitNameDisplay: run `match`.
// Note: The call it hooks (PoseStack.pushPose) isn't mapped to a Rust function yet.
//
// Game calls the Java code makes here, and what they are in Horizon:
//   PoseStack.pushPose -> (not mapped yet)
//   LivingEntityRenderer.<init> -> (not mapped yet)
//   AvatarRenderer.shouldShowName -> (not mapped yet)
//   AvatarRenderer.submitNameDisplay -> (not mapped yet)
//
// Decompiled Java, com/wildfire/fabric/client/mixins/AvatarRendererMixin.java:35:
// | @Inject(
// |    method = "submitNameDisplay(Lnet/minecraft/client/renderer/entity/state/AvatarRenderState;Lcom/mojang/blaze3d/vertex/PoseStack;Lnet/minecraft/client/renderer/SubmitNodeCollector;Lnet/minecraft/client/renderer/state/level/CameraRenderState;)V",
// |    at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/vertex/PoseStack;pushPose()V", shift = Shift.AFTER)
// | )
// | public void renderNametag(AvatarRenderState state, PoseStack poseStack, SubmitNodeCollector submitNodeCollector, CameraRenderState camera, CallbackInfo ci) {
// |    WildfireClientEventHandler.onPlayerNametag(state, submitNodeCollector, poseStack, camera);
// | }
