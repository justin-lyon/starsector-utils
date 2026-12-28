<script setup>
import { ref, watch } from 'vue'
import { pictureUrl } from '../utils/pictures.js'

// A small picture of a weapon, fighter or hullmod. `layers` are drawn on top of each other.
const props = defineProps({
  layers: { type: Array, required: true },
  size: { type: Number, default: 40 },
})
const failed = ref([])
watch(
  () => props.layers,
  () => (failed.value = []),
)
</script>

<template>
  <span
    class="frame"
    :style="{ width: `${size}px`, height: `${size}px` }"
  >
    <template
      v-for="layer in layers"
      :key="layer"
    >
      <img
        v-if="layer && !failed.includes(layer)"
        :src="pictureUrl(layer)"
        alt=""
        loading="lazy"
        @error="failed.push(layer)"
      />
    </template>
  </span>
</template>

<style scoped>
.frame {
  position: relative;
  display: inline-block;
  flex: none;
  border-radius: 8px;
  background: rgb(var(--v-theme-background));
  overflow: hidden;
}
img {
  position: absolute;
  inset: 5%;
  width: 90%;
  height: 90%;
  object-fit: scale-down;
}
</style>
