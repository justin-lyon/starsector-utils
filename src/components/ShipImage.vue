<script setup>
import { ref, watch } from 'vue'
import { pictureUrl } from '../utils/pictures.js'

const props = defineProps({
  ship: { type: Object, required: true },
  size: { type: Number, required: true },
})
const failed = ref(false)
watch(
  () => props.ship.id,
  () => (failed.value = false),
)
</script>

<template>
  <!-- Pictures come from the player's own copy of the game, so one can be missing. -->
  <div
    class="frame"
    :style="{ width: `${size}px`, height: `${size}px` }"
  >
    <img
      v-if="!failed"
      :src="pictureUrl(ship.sprite)"
      alt=""
      loading="lazy"
      @error="failed = true"
    />
    <span
      v-else
      class="muted"
      aria-hidden="true"
      >{{ ship.name.charAt(0) }}</span
    >
  </div>
</template>

<style scoped>
.frame {
  display: flex;
  align-items: center;
  justify-content: center;
  flex: none;
  overflow: hidden;
  border-radius: 12px;
  background: rgb(var(--v-theme-background));
}
img {
  display: block;
  width: 90%;
  height: 90%;
  object-fit: scale-down;
}
</style>
