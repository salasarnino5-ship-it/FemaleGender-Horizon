// Not ported yet: the Java @WrapOperation(INVOKE) on ItemStack.addAttributeTooltips (ItemStackMixin.appendPhysicsStats).
// Why it's off: No Horizon function mapped for ItemStack.addAttributeTooltips (run `match`, or map it in a --mappings file).
// horizon-mixins kind: WRAP_OPERATION
// Note: No Horizon function known for ItemStack.addAttributeTooltips: run `match`.
// Note: The call it hooks (ItemStack.forEachModifier) isn't mapped to a Rust function yet.
//
// Game calls the Java code makes here, and what they are in Horizon:
//   DataComponents.EQUIPPABLE -> (not mapped yet)
//   EquipmentSlotGroup.CHEST -> (not mapped yet)
//   ItemStack.addAttributeTooltips -> (not mapped yet)
//   ItemStack.forEachModifier -> (not mapped yet)
//   ItemStack.get -> (not mapped yet)
//
// Decompiled Java, com/wildfire/fabric/client/mixins/ItemStackMixin.java:25:
// | @WrapOperation(
// |    method = "addAttributeTooltips",
// |    at = @At(
// |       value = "INVOKE",
// |       target = "Lnet/minecraft/world/item/ItemStack;forEachModifier(Lnet/minecraft/world/entity/EquipmentSlotGroup;Lorg/apache/commons/lang3/function/TriConsumer;)V"
// |    )
// | )
// | public void appendPhysicsStats(
// |    ItemStack instance,
// |    EquipmentSlotGroup slot,
// |    TriConsumer<Holder<Attribute>, AttributeModifier, Display> consumers,
// |    Operation<Void> original,
// |    @Local(name = "first") MutableBoolean first,
// |    @Local(argsOnly = true) @Nullable Player player,
// |    @Local(argsOnly = true) Consumer<Component> consumer
// | ) {
// |    original.call(new Object[]{instance, slot, consumers});
// |    if (slot == EquipmentSlotGroup.CHEST && first.isFalse()) {
// |       ItemStack item = (ItemStack)this;
// |       if (item.get(DataComponents.EQUIPPABLE) != null) {
// |          WildfireClientEventHandler.renderTooltip(item, consumer, player);
// |       }
// |    }
// | }
