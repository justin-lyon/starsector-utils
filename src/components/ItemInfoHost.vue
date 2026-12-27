<script setup>
import { defineAsyncComponent } from 'vue'
import { hovered } from '../composables/useItemInfo.js'

// Kept apart from App so that moving the mouse redraws only the popover. It
// loads on first use, because it needs the full list of weapons and hullmods.
const ItemInfoPopover = defineAsyncComponent(() => import('./ItemInfoPopover.vue'))
</script>

<template>
  <ItemInfoPopover v-if="hovered" />
</template>
