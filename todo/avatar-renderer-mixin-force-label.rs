// Not ported yet: the Java @ModifyReturnValue(RETURN) on AvatarRenderer.shouldShowName (AvatarRendererMixin.forceLabel).
// Why it's off: No Horizon function mapped for AvatarRenderer.shouldShowName (run `match`, or map it in a --mappings file).
// horizon-mixins kind: RETURN
// Note: No Horizon function known for AvatarRenderer.shouldShowName: run `match`.
//
// Game calls the Java code makes here, and what they are in Horizon:
//   PoseStack.pushPose -> (not mapped yet)
//   LivingEntityRenderer.<init> -> (not mapped yet)
//   AvatarRenderer.shouldShowName -> (not mapped yet)
//   AvatarRenderer.submitNameDisplay -> (not mapped yet)
//
// Decompiled Java, com/wildfire/fabric/client/mixins/AvatarRendererMixin.java:30:
// | @ModifyReturnValue(method = "shouldShowName(Lnet/minecraft/world/entity/Avatar;D)Z", at = @At("RETURN"))
// | public boolean forceLabel(boolean original, @Local(argsOnly = true) Avatar entity) {
// |    return LoaderAgnostics.INSTANCE.isDevelopmentEnv() && entity instanceof LocalPlayer && ClientConfig.INSTANCE.displayOwnNameTag() ? true : original;
// | }
