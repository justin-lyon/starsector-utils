<script setup>
import { computed } from 'vue'
import { vItemInfo } from '../directives/itemInfo.js'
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
  // Emits `add` for each item picked and stays open, instead of holding one item.
  adding: Boolean,
})
const emit = defineEmits(['add'])
const model = defineModel({ type: String, default: null })

const rows = computed(() =>
  props.items.map((i) => ({ ...i, props: { disabled: Boolean(i.problem) } })),
)
// A list that takes several items stays open. It's always empty, so each pick is a new one.
const NONE = []
const choose = (value) => {
  if (!props.adding) model.value = value
  else if (value.length) emit('add', value.at(-1))
}
const search = (value, query, item) => {
  const raw = item?.raw ?? item
  return `${raw.title} ${raw.subtitle ?? ''}`.toLowerCase().includes(query.toLowerCase())
}
</script>

<template>
  <v-autocomplete
    :model-value="adding ? NONE : model"
    :multiple="adding"
    :clear-on-select="adding"
    :items="rows"
    :label="label"
    :placeholder="placeholder"
    persistent-placeholder
    :clearable="clearable"
    density="compact"
    :custom-filter="search"
    @click="selectText"
    @focusin="selectText"
    @update:model-value="choose"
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
