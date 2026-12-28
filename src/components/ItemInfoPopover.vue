<script setup>
import { computed, nextTick, ref, watch } from 'vue'
import { useHoveredItemStore } from '../stores/hoveredItem.js'
import { itemInfo } from '../utils/itemInfo.js'
import ItemImage from './ItemImage.vue'

const hovered = useHoveredItemStore()
const info = computed(() => hovered.item && itemInfo(hovered.item))
const box = ref(null)
const place = ref({ left: '0px', top: '0px', visibility: 'hidden' })

const GAP = 16
const EDGE = 8

// Sits beside the cursor, and moves to its other side near an edge of the window.
watch(
  () => hovered.item,
  async () => {
    await nextTick()
    if (!box.value || !hovered.item) return
    const { x, y } = hovered.item
    const { offsetWidth: width, offsetHeight: height } = box.value
    const fitsRight = x + GAP + width + EDGE <= window.innerWidth
    const fitsLeft = x - GAP - width >= EDGE
    const lowest = window.innerHeight - height - EDGE
    const top =
      fitsRight || fitsLeft
        ? Math.min(y + GAP, lowest)
        : y + GAP <= lowest
          ? y + GAP
          : y - GAP - height
    const left = fitsRight ? x + GAP : fitsLeft ? x - GAP - width : EDGE
    place.value = { left: `${left}px`, top: `${Math.max(EDGE, top)}px` }
  },
  { immediate: true },
)
</script>

<template>
  <Teleport to="body">
    <div
      v-if="info"
      ref="box"
      class="v-theme--sector info"
      role="tooltip"
      :style="place"
    >
      <div class="head">
        <ItemImage
          :layers="info.layers"
          :size="48"
        />
        <div>
          <div class="text-title-medium">{{ info.title }}</div>
          <div class="muted text-body-small">{{ info.subtitle }}</div>
        </div>
      </div>
      <p
        v-if="info.problem"
        class="problem text-body-medium"
      >
        {{ info.problem }}
      </p>
      <dl v-if="info.rows.length">
        <div
          v-for="[label, value] in info.rows"
          :key="label"
          class="row"
        >
          <dt class="muted">{{ label }}</dt>
          <dd class="num">{{ value }}</dd>
        </div>
      </dl>
      <p
        v-if="info.highlight"
        class="highlight text-body-small"
      >
        {{ info.highlight }}
      </p>
      <p
        v-if="info.text"
        class="text text-body-medium"
      >
        {{ info.text }}
      </p>
      <div
        v-if="info.builtInText"
        class="built-in text-body-medium"
      >
        <span class="highlight">{{ info.builtIn ? 'Built-in Effect' : 'If Built In' }}</span>
        <p class="text">{{ info.builtInText }}</p>
      </div>
      <p
        v-if="info.lore"
        class="lore muted text-body-small"
      >
        {{ info.lore }}
      </p>
    </div>
  </Teleport>
</template>

<style scoped>
.info {
  position: fixed;
  z-index: 3000;
  width: 380px;
  max-width: calc(100vw - 16px);
  max-height: calc(100vh - 16px);
  overflow: hidden;
  padding: 14px 16px;
  border: 1px solid rgb(var(--v-theme-surface-variant));
  border-radius: 12px;
  background: rgb(var(--v-theme-surface));
  color: rgb(var(--v-theme-on-surface));
  box-shadow: 0 8px 28px rgb(0 0 0 / 0.55);
  pointer-events: none;
}
.head {
  display: flex;
  gap: 12px;
  align-items: center;
}
dl {
  margin: 10px 0 0;
}
.row {
  display: flex;
  justify-content: space-between;
  gap: 16px;
  padding: 2px 0;
  font-size: 0.8125rem;
}
dd {
  margin: 0;
  text-align: right;
}
.highlight {
  color: rgb(var(--v-theme-secondary));
}
.problem {
  margin-top: 8px;
  color: rgb(var(--v-theme-error));
}
.text,
.built-in {
  margin-top: 10px;
}
.text {
  white-space: pre-line;
}
.built-in .text {
  margin-top: 0;
}
p.highlight {
  margin-top: 6px;
}
.lore {
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 5;
  overflow: hidden;
  margin-top: 10px;
}
</style>
