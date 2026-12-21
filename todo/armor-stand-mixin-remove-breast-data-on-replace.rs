// Not ported yet: the Java @ModifyArg(INVOKE) on ArmorStand.swapItem (ArmorStandMixin.removeBreastDataOnReplace).
// Why it's off: No Horizon function mapped for ArmorStand.swapItem (run `match`, or map it in a --mappings file).
// horizon-mixins kind: MODIFY_ARG
// Note: No Horizon function known for ArmorStand.swapItem: run `match`.
// Note: The call it hooks (Player.setItemInHand) isn't mapped to a Rust function yet.
//
// Game calls the Java code makes here, and what they are in Horizon:
//   EquipmentSlot.CHEST -> (not mapped yet)
//   LivingEntity.<init> -> (not mapped yet)
//   ArmorStand.brokenByAnything -> (not mapped yet)
//   ArmorStand.setItemSlot -> (not mapped yet)
//   ArmorStand.swapItem -> (not mapped yet)
//   Player.level -> (not mapped yet)
//   Player.setItemInHand -> (not mapped yet)
//   ItemStack.isEmpty -> (not mapped yet)
//   Level.isClientSide -> (not mapped yet)
//   Block.popResource -> (not mapped yet)
//
// Decompiled Java, com/wildfire/common/mixins/ArmorStandMixin.java:39:
// | @ModifyArg(
// |    method = "swapItem",
// |    at = @At(
// |       value = "INVOKE",
// |       target = "Lnet/minecraft/world/entity/player/Player;setItemInHand(Lnet/minecraft/world/InteractionHand;Lnet/minecraft/world/item/ItemStack;)V"
// |    ),
// |    index = 1
// | )
// | public ItemStack removeBreastDataOnReplace(ItemStack stack, @Local(argsOnly = true) Player player) {
// |    if (!player.level().isClientSide()) {
// |       BreastDataComponent.removeFromStack(stack);
// |    }
// |
// |    return stack;
// | }
