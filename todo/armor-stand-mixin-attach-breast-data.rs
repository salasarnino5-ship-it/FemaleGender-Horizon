// Not ported yet: the Java @ModifyArg(INVOKE) on ArmorStand.swapItem (ArmorStandMixin.attachBreastData).
// Why it's off: No Horizon function mapped for ArmorStand.swapItem (run `match`, or map it in a --mappings file).
// horizon-mixins kind: MODIFY_ARG
// Note: No Horizon function known for ArmorStand.swapItem: run `match`.
// Note: The call it hooks (ArmorStand.setItemSlot) isn't mapped to a Rust function yet.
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
// Decompiled Java, com/wildfire/common/mixins/ArmorStandMixin.java:22:
// | @ModifyArg(
// |    method = "swapItem",
// |    at = @At(
// |       value = "INVOKE",
// |       target = "Lnet/minecraft/world/entity/decoration/ArmorStand;setItemSlot(Lnet/minecraft/world/entity/EquipmentSlot;Lnet/minecraft/world/item/ItemStack;)V"
// |    ),
// |    index = 1
// | )
// | public ItemStack attachBreastData(ItemStack stack, @Local(argsOnly = true) EquipmentSlot slot, @Local(argsOnly = true) Player player) {
// |    if (!this.level().isClientSide() && slot == EquipmentSlot.CHEST && !stack.isEmpty()) {
// |       BreastDataComponent.writeToStack(player, stack);
// |       return stack;
// |    } else {
// |       return stack;
// |    }
// | }
