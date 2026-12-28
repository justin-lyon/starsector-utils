<script setup>
import { defineAsyncComponent } from 'vue'
import { useHoveredItemStore } from '../stores/hoveredItem.js'

const hovered = useHoveredItemStore()

// Kept apart from App so that moving the mouse redraws only the popover. It
// loads on first use, because it needs the full list of weapons and hullmods.
const ItemInfoPopover = defineAsyncComponent(() => import('./ItemInfoPopover.vue'))
</script>

<template>
  <ItemInfoPopover v-if="hovered.item" />
</template>
