// Not ported yet: the Java @Inject(INVOKE) on LivingEntity.handleDamageEvent (LivingEntityMixin.playGenderHurtSound).
// Why it's off: No Horizon function mapped for LivingEntity.handleDamageEvent (run `match`, or map it in a --mappings file).
// horizon-mixins kind: BEFORE_CALL
// Note: Only whole statements, plain let initializers and block tails can be selected.
// Note: No Horizon function known for LivingEntity.handleDamageEvent: run `match`.
// Note: The call it hooks (LivingEntity.playSound) isn't mapped to a Rust function yet.
//
// Game calls the Java code makes here, and what they are in Horizon:
//   Avatar.level -> (not mapped yet)
//   LivingEntity.handleDamageEvent -> (not mapped yet)
//   LivingEntity.playSound -> (not mapped yet)
//   Level.isClientSide -> (not mapped yet)
//
// Decompiled Java, com/wildfire/client/mixins/LivingEntityMixin.java:17:
// | @Inject(
// |    method = "handleDamageEvent",
// |    at = @At(value = "INVOKE", target = "Lnet/minecraft/world/entity/LivingEntity;playSound(Lnet/minecraft/sounds/SoundEvent;FF)V")
// | )
// | public void playGenderHurtSound(DamageSource damageSource, CallbackInfo ci) {
// |    if (!ClientConfig.config().overrides().disableSoundReplacement().get()) {
// |       LivingEntity config = (LivingEntity)this;
// |       if (config instanceof Avatar avatar && avatar.level().isClientSide()) {
// |          if (!ClientHelper.INSTANCE.shouldOverlayHurtSound(avatar)) {
// |             return;
// |          }
// |
// |          if (WildfireClientAPI.getConfig(avatar) instanceof AbstractAvatarConfigHolder avatarConfig) {
// |             avatarConfig.tryPlayHurtSound(avatar);
// |          }
// |       }
// |    }
// | }
