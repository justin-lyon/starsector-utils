<script setup>
import { vItemInfo } from '../composables/useItemInfo.js'
import ItemImage from './ItemImage.vue'
import ItemSelect from './ItemSelect.vue'

// A row for choosing what goes in a weapon mount or fighter bay. The default
// slot describes it, and the `action` slot is for a button at the end.
defineProps({
  number: { type: Number, required: true },
  label: { type: String, required: true },
  // For ItemSelect.
  items: { type: Array, required: true },
  // Gives what the popover needs to describe an item, from its id.
  info: { type: Function, required: true },
  // The chosen item's pictures and ordnance points.
  layers: { type: Array, required: true },
  cost: { type: Number, default: 0 },
})
const chosen = defineModel({ type: String, default: null })
</script>

<template>
  <div
    v-item-info="info(chosen)"
    class="slot"
  >
    <span class="number num">{{ number }}</span>
    <ItemImage
      :layers="layers"
      :size="44"
    />
    <div><slot /></div>
    <ItemSelect
      v-model="chosen"
      class="pick"
      :items="items"
      :label="label"
      :info="info"
    />
    <span class="cost num text-body-medium">{{ chosen ? `${cost} OP` : '' }}</span>
    <slot name="action" />
  </div>
</template>

<style scoped>
.slot {
  display: grid;
  grid-template-columns: 24px 44px minmax(150px, 220px) minmax(180px, 1fr) 52px 40px;
  gap: 6px 12px;
  align-items: center;
  padding: 9px 0;
  border-bottom: 1px solid rgba(var(--v-theme-surface-variant), 0.5);
  scroll-margin: 100px;
}
.number {
  color: rgb(var(--v-theme-on-surface-variant));
  text-align: right;
}
.cost {
  text-align: right;
}
@media (max-width: 720px) {
  .slot {
    grid-template-columns: 20px 44px minmax(0, 1fr) 52px 40px;
  }
  .pick {
    grid-column: 1 / -1;
    grid-row: 2;
  }
}
</style>
