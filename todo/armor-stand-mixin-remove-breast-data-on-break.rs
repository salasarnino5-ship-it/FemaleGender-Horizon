// Not ported yet: the Java @ModifyArg(INVOKE) on ArmorStand.brokenByAnything (ArmorStandMixin.removeBreastDataOnBreak).
// Why it's off: No Horizon function mapped for ArmorStand.brokenByAnything (run `match`, or map it in a --mappings file).
// horizon-mixins kind: MODIFY_ARG
// Note: No Horizon function known for ArmorStand.brokenByAnything: run `match`.
// Note: The call it hooks (Block.popResource) isn't mapped to a Rust function yet.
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
// Decompiled Java, com/wildfire/common/mixins/ArmorStandMixin.java:55:
// | @ModifyArg(
// |    method = "brokenByAnything",
// |    at = @At(
// |       value = "INVOKE",
// |       target = "Lnet/minecraft/world/level/block/Block;popResource(Lnet/minecraft/world/level/Level;Lnet/minecraft/core/BlockPos;Lnet/minecraft/world/item/ItemStack;)V"
// |    ),
// |    index = 2
// | )
// | public ItemStack removeBreastDataOnBreak(ItemStack stack) {
// |    if (!this.level().isClientSide()) {
// |       BreastDataComponent.removeFromStack(stack);
// |    }
// |
// |    return stack;
// | }
