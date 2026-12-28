<script setup>
import { computed } from 'vue'
import { vItemInfo } from '../composables/useItemInfo.js'
import ItemImage from './ItemImage.vue'
import { selectText } from '../utils/selectText.js'

// A searchable list of things to fit. Each item has: value, title, subtitle, cost, layers, problem.
// Items with a `problem` are shown but can't be picked. `info` turns an item's id into details to show on hover.
const props = defineProps({
  label: { type: String, required: true },
  info: { type: Function, required: true },
  items: { type: Array, required: true },
  placeholder: { type: String, default: 'Empty' },
  clearable: { type: Boolean, default: true },
})
const model = defineModel({ type: String, default: null })

const rows = computed(() =>
  props.items.map((i) => ({ ...i, props: { disabled: Boolean(i.problem) } })),
)
const search = (value, query, item) => {
  const raw = item?.raw ?? item
  return `${raw.title} ${raw.subtitle ?? ''}`.toLowerCase().includes(query.toLowerCase())
}
</script>

<template>
  <v-autocomplete
    v-model="model"
    :items="rows"
    :label="label"
    :placeholder="placeholder"
    persistent-placeholder
    :clearable="clearable"
    density="compact"
    :custom-filter="search"
    @click="selectText"
    @focusin="selectText"
  >
    <template #item="{ props: itemProps, item }">
      <v-list-item
        v-item-info="info?.((item.raw ?? item).value)"
        v-bind="itemProps"
        class="option"
        :subtitle="(item.raw ?? item).problem || (item.raw ?? item).subtitle"
      >
        <template #prepend>
          <ItemImage
            :layers="(item.raw ?? item).layers"
            class="mr-3"
          />
        </template>
        <template #append>
          <span class="num text-body-small ml-3">{{ (item.raw ?? item).cost }} OP</span>
        </template>
      </v-list-item>
    </template>
  </v-autocomplete>
</template>

<style scoped>
/* Items that can't be picked still show their details on hover. */
.option.v-list-item--disabled {
  pointer-events: auto;
  cursor: default;
}
</style>
