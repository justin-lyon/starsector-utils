<script setup>
import { computed, ref, watch } from 'vue'
import { pictureUrl } from '../utils/pictures.js'

// The ship's picture with a numbered marker on each weapon mount.
const props = defineProps({
  ship: { type: Object, required: true },
  filled: { type: Object, required: true },
  active: { type: String, default: undefined },
})
defineEmits(['pick'])

const missing = ref(false)
watch(
  () => props.ship.id,
  () => (missing.value = false),
)

const HEIGHT = 340
const WIDTH = 330
const scale = computed(() =>
  Math.min(HEIGHT / props.ship.image.height, WIDTH / props.ship.image.width, 3),
)
const px = (n) => `${n * scale.value}px`
</script>

<template>
  <div class="map">
    <div
      class="ship"
      :style="{ width: px(ship.image.width), height: px(ship.image.height) }"
    >
      <img
        v-if="!missing"
        :src="pictureUrl(ship.sprite)"
        :alt="`${ship.name} seen from above`"
        @error="missing = true"
      />
      <button
        v-for="(slot, i) in ship.slots"
        :key="slot.id"
        type="button"
        class="marker"
        :class="[slot.size.toLowerCase(), { filled: filled[slot.id], active: active === slot.id }]"
        :style="{ left: px(slot.x), top: px(slot.y) }"
        :aria-label="`Go to weapon mount ${i + 1}`"
        @click="$emit('pick', slot.id)"
      >
        {{ i + 1 }}
      </button>
    </div>
  </div>
</template>

<style scoped>
.map {
  display: flex;
  justify-content: center;
  padding: 20px;
  border-radius: 16px;
  background: rgb(var(--v-theme-background));
}
.ship {
  position: relative;
}
img {
  display: block;
  width: 100%;
  height: 100%;
}
.marker {
  position: absolute;
  display: grid;
  place-items: center;
  transform: translate(-50%, -50%);
  padding: 0;
  border: 1.5px solid rgb(var(--v-theme-on-surface));
  border-radius: 50%;
  background: rgba(var(--v-theme-background), 0.8);
  color: rgb(var(--v-theme-on-surface));
  font:
    500 10px/1 Roboto,
    sans-serif;
  cursor: pointer;
}
.small {
  width: 18px;
  height: 18px;
}
.medium {
  width: 22px;
  height: 22px;
}
.large {
  width: 27px;
  height: 27px;
  font-size: 12px;
}
.filled {
  border-color: rgb(var(--v-theme-primary));
  background: rgb(var(--v-theme-primary));
  color: rgb(var(--v-theme-on-primary));
}
.active,
.marker:hover,
.marker:focus-visible {
  outline: 3px solid rgb(var(--v-theme-secondary));
  z-index: 1;
}
</style>
