<script setup>
import { computed, nextTick } from 'vue'
import { mdiContentCopy } from '@mdi/js'
import { weaponById, weaponCost, weaponsFor } from '../utils/fitting.js'
import { DAMAGE_TYPES } from '../utils/itemInfo.js'
import { MOUNT_SIZES, MOUNT_TYPES } from '../utils/shipSearch.js'
import FittingSlot from './FittingSlot.vue'

const props = defineProps({
  ship: { type: Object, required: true },
  showHidden: Boolean,
})
const fit = defineModel({ type: Object, required: true })
// The id of the mount being changed.
const active = defineModel('active', { type: String, default: null })

const weaponInfo = (id) => ({ kind: 'weapon', id, ship: props.ship, fit: fit.value })
const weaponChoice = (w) => ({
  value: w.id,
  title: w.name,
  subtitle: [
    MOUNT_SIZES[w.size],
    DAMAGE_TYPES[w.damageType]?.name,
    w.stats.range && `${w.stats.range.toLocaleString()} range`,
  ]
    .filter(Boolean)
    .join(' · '),
  cost: weaponCost(props.ship, fit.value, w),
  layers: [w.sprite, w.gunSprite],
})
// Mounts of the same size and type share one list.
const weaponChoices = computed(() => {
  const lists = {}
  for (const slot of props.ship.slots)
    lists[`${slot.size}|${slot.type}`] ??= weaponsFor(slot, props.showHidden).map(weaponChoice)
  return lists
})
function choicesFor(slot) {
  const list = weaponChoices.value[`${slot.size}|${slot.type}`]
  // A preset can hold a hidden weapon: keep it listed so its name still shows.
  const current = weaponIn(slot)
  return !current || list.some((w) => w.value === current.id)
    ? list
    : [weaponChoice(current), ...list]
}
const weaponIn = (slot) => weaponById.get(fit.value.weapons[slot.id])
function setWeapon(slot, id) {
  if (id) fit.value.weapons[slot.id] = id
  else delete fit.value.weapons[slot.id]
}
const twins = (slot) =>
  props.ship.slots.filter((s) => s.id !== slot.id && s.size === slot.size && s.type === slot.type)
const copyToTwins = (slot) => twins(slot).forEach((s) => setWeapon(s, fit.value.weapons[slot.id]))

function facing(angle) {
  const a = ((((angle + 180) % 360) + 360) % 360) - 180
  if (Math.abs(a) <= 22) return 'faces front'
  if (Math.abs(a) >= 158) return 'faces rear'
  const side = a > 0 ? 'left' : 'right'
  if (Math.abs(a) < 68) return `faces front ${side}`
  return Math.abs(a) > 112 ? `faces rear ${side}` : `faces ${side}`
}
const slotLabel = (slot) => `${MOUNT_SIZES[slot.size]} ${MOUNT_TYPES[slot.type]}`
const slotNote = (slot) =>
  [
    slot.mount === 'HARDPOINT' ? 'Hardpoint' : 'Turret',
    facing(slot.angle),
    `${Math.round(slot.arc)}° arc`,
  ].join(' · ')

const rowId = (id) => `slot-${id.replace(/\s/g, '-')}`
/** Show a mount and get ready to change it. */
async function goTo(id) {
  active.value = id
  await nextTick()
  const row = document.getElementById(rowId(id))
  row?.scrollIntoView({ behavior: 'smooth', block: 'center' })
  row?.querySelector('input')?.focus({ preventScroll: true })
}
defineExpose({ goTo })
</script>

<template>
  <section aria-label="Weapons">
    <h2 class="text-title-large mb-3">Weapons</h2>
    <p
      v-if="!ship.slots.length"
      class="muted"
    >
      This ship has no weapon mounts to fill.
    </p>
    <FittingSlot
      v-for="(slot, i) in ship.slots"
      :id="rowId(slot.id)"
      :key="slot.id"
      :model-value="fit.weapons[slot.id] ?? null"
      :number="i + 1"
      :label="`Mount ${i + 1}`"
      :items="choicesFor(slot)"
      :info="weaponInfo"
      :layers="[weaponIn(slot)?.sprite, weaponIn(slot)?.gunSprite]"
      :cost="weaponIn(slot) && weaponCost(ship, fit, weaponIn(slot))"
      @update:model-value="(id) => setWeapon(slot, id)"
      @focusin="active = slot.id"
    >
      <div>{{ slotLabel(slot) }}</div>
      <div class="muted text-body-small">{{ slotNote(slot) }}</div>
      <template #action>
        <v-btn
          :style="{ visibility: fit.weapons[slot.id] && twins(slot).length ? 'visible' : 'hidden' }"
          :icon="mdiContentCopy"
          variant="text"
          size="small"
          :title="`Copy to all ${slotLabel(slot)} mounts`"
          :aria-label="`Copy to all ${slotLabel(slot)} mounts`"
          @click="copyToTwins(slot)"
        />
      </template>
    </FittingSlot>
    <p
      v-if="ship.weapons.length"
      class="muted text-body-medium mt-3"
    >
      Built into the ship: {{ ship.weapons.join(', ') }}.
    </p>
  </section>
</template>
