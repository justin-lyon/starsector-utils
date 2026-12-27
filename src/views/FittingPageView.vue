<script setup>
import { computed, nextTick, onActivated, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { mdiAlertOutline, mdiContentCopy, mdiContentSaveOutline, mdiExportVariant, mdiImport, mdiPlaylistPlus } from '@mdi/js'
import { APP_NAME } from '../router/index.js'
import { findShip, fittingPath, savedPath, shipPath, ships } from '../utils/ships.js'
import { HULL_SIZES, MOUNT_SIZES, MOUNT_TYPES } from '../utils/shipSearch.js'
import { MAX_FLUX, cleanFit, emptyFit, fitFromLoadout, fitProblems, fluxLimit, fluxStats, isEmptyFit, isOtherVersion, loadoutsFor, openBays, pointsUsed, sameFit, weaponById, weaponCost, weaponsFor, wingById, wings } from '../utils/fitting.js'
import { useFitting } from '../composables/useFitting.js'
import { vItemInfo } from '../composables/useItemInfo.js'
import { useSavedFittings } from '../composables/useSavedFittings.js'
import { startup } from '../utils/startup.js'
import { DAMAGE_TYPES } from '../utils/itemInfo.js'
import { fluxBuildUp } from '../utils/flux.js'
import AddToFleetDialog from '../components/AddToFleetDialog.vue'
import ExportFittingsDialog from '../components/ExportFittingsDialog.vue'
import ImportFittingsDialog from '../components/ImportFittingsDialog.vue'
import NoticeBar from '../components/NoticeBar.vue'
import SaveFittingDialog from '../components/SaveFittingDialog.vue'
import FittingHullmods from '../components/FittingHullmods.vue'
import FluxInput from '../components/FluxInput.vue'
import ItemImage from '../components/ItemImage.vue'
import ItemSelect from '../components/ItemSelect.vue'
import ShipSlotMap from '../components/ShipSlotMap.vue'
import { selectText } from '../utils/selectText.js'

const props = defineProps({ slug: String, savedId: String })
const router = useRouter()

const ship = computed(() => (props.slug ? findShip(props.slug) : null))
const fit = useFitting(ship)
const showHidden = ref(false)
const activeSlot = ref(null)

const shipChoices = computed(() =>
  ships
    .filter((s) => showHidden.value || !s.hidden || s.id === ship.value?.id)
    .map((s) => ({ title: s.name, value: s.slug, props: { subtitle: `${HULL_SIZES[s.size]} · ${s.tech}` } })),
)
const chooseShip = (slug) => slug && router.push(fittingPath({ slug }))

const presets = computed(() => loadoutsFor(ship.value).map((l) => ({ title: l.name || 'Default', value: l.id })))
function loadPreset(id) {
  const preset = loadoutsFor(ship.value).find((l) => l.id === id)
  if (preset) replaceFit(fitFromLoadout(ship.value, preset), `Loaded the ${preset.name || 'Default'} preset.`)
}

// ---- Saved fittings ----

const { saved, find, findNamed } = useSavedFittings()
const notice = ref(null)
const saving = ref(false)
const exporting = ref(false)
const importing = ref(false)

const savedAs = computed(() => (ship.value && fit.value.name ? findNamed(ship.value.id, fit.value.name) : null))
const unchanged = computed(() => savedAs.value && sameFit(cleanFit(ship.value, savedAs.value.fit), fit.value))

/** Swap in another fit. If that would lose work that isn't saved anywhere, offer to undo it. */
function replaceFit(next, text) {
  const old = JSON.parse(JSON.stringify(fit.value))
  const on = ship.value
  const kept = isEmptyFit(old) || sameFit(old, next) || saved.value.some((s) => s.shipId === on.id && sameFit(cleanFit(on, s.fit), old))
  fit.value = next
  const undo = () => {
    if (ship.value === on) fit.value = old
  }
  notice.value = kept ? { text } : { text, action: 'Undo', run: undo }
}

// A link with ?saved=id opens that fitting. The id then leaves the address, so a refresh keeps later edits.
watch(
  [() => props.savedId, ship],
  ([id, on]) => {
    if (!id || !on) return
    const entry = find(id)
    if (entry?.shipId === on.id) replaceFit({ ...cleanFit(on, entry.fit), name: entry.name }, `Opened “${entry.name}”.`)
    else notice.value = { text: 'That fitting is no longer saved.' }
    router.replace(fittingPath(on)).then(() => setTitle())
  },
  { immediate: true },
)

function onImported({ added, existing, message }) {
  const [one, ...more] = [...added, ...existing]
  const on = ships.find((s) => s.id === one.shipId)
  notice.value = { text: message, action: more.length ? 'View' : 'Open', run: () => router.push(more.length ? '/fittings' : savedPath(on, one.id)) }
}
function onSaved(entry) {
  fit.value.name = entry.name
  fit.value.gameVersion = entry.fit.gameVersion
  if (savingForFleet.value) return chooseFleet(entry)
  notice.value = { text: `Saved “${entry.name}”.`, action: 'View Saved', run: () => router.push('/fittings') }
}

// Fleets hold saved fittings, so one with changes is saved first.
const savingForFleet = ref(false)
const addingToFleet = ref(false)
const forFleet = ref(null)
function chooseFleet(entry) {
  forFleet.value = entry
  addingToFleet.value = true
}
function addToFleet() {
  if (unchanged.value) return chooseFleet(savedAs.value)
  savingForFleet.value = true
  saving.value = true
}
watch(saving, (now) => now || (savingForFleet.value = false))
const onAddedToFleet = ({ fleet, message }) => (notice.value = { text: message, action: 'View Fleet', run: () => router.push(`/fleets/${fleet.id}`) })

const points = computed(() => pointsUsed(ship.value, fit.value))
const left = computed(() => ship.value.stats.ordnancePoints - points.value.total)
const problems = computed(() => fitProblems(ship.value, fit.value))
const flux = computed(() => fluxStats(ship.value, fit.value))
const buildUp = computed(() => fluxBuildUp(ship.value, fit.value))
const perSecond = (n) => `${Math.round(n).toLocaleString()} / sec`
const signed = (n) => `${Math.round(n) > 0 ? '+' : ''}${perSecond(n)}`.replace('-', '−')
const timeToFull = computed(() => {
  const seconds = buildUp.value.secondsToFull
  return seconds == null ? 'Never' : `${seconds < 10 ? seconds.toFixed(1) : Math.round(seconds).toLocaleString()} sec`
})
const maxFlux = computed(() => MAX_FLUX[ship.value.size])

const weaponInfo = (id) => ({ kind: 'weapon', id, ship: ship.value, fit: fit.value })
const wingInfo = (id) => ({ kind: 'wing', id, ship: ship.value, fit: fit.value })
const weaponChoice = (w) => ({
  value: w.id,
  title: w.name,
  subtitle: [MOUNT_SIZES[w.size], DAMAGE_TYPES[w.damageType]?.name, w.stats.range && `${w.stats.range.toLocaleString()} range`].filter(Boolean).join(' · '),
  cost: weaponCost(ship.value, fit.value, w),
  layers: [w.sprite, w.gunSprite],
})
// Mounts of the same size and type share one list.
const weaponChoices = computed(() => {
  const lists = {}
  for (const slot of ship.value.slots) lists[`${slot.size}|${slot.type}`] ??= weaponsFor(slot, showHidden.value).map(weaponChoice)
  return lists
})
function choicesFor(slot) {
  const list = weaponChoices.value[`${slot.size}|${slot.type}`]
  // A preset can hold a hidden weapon: keep it listed so its name still shows.
  const current = weaponById.get(fit.value.weapons[slot.id])
  return !current || list.some((w) => w.value === current.id) ? list : [weaponChoice(current), ...list]
}
function setWeapon(slot, id) {
  if (id) fit.value.weapons[slot.id] = id
  else delete fit.value.weapons[slot.id]
}
const twins = (slot) => ship.value.slots.filter((s) => s.id !== slot.id && s.size === slot.size && s.type === slot.type)
const copyToTwins = (slot) => twins(slot).forEach((s) => setWeapon(s, fit.value.weapons[slot.id]))

function facing(angle) {
  const a = (((angle + 180) % 360) + 360) % 360 - 180
  if (Math.abs(a) <= 22) return 'faces front'
  if (Math.abs(a) >= 158) return 'faces rear'
  const side = a > 0 ? 'left' : 'right'
  if (Math.abs(a) < 68) return `faces front ${side}`
  return Math.abs(a) > 112 ? `faces rear ${side}` : `faces ${side}`
}
const slotLabel = (slot) => `${MOUNT_SIZES[slot.size]} ${MOUNT_TYPES[slot.type]}`
const slotNote = (slot) => [slot.mount === 'HARDPOINT' ? 'Hardpoint' : 'Turret', facing(slot.angle), `${Math.round(slot.arc)}° arc`].join(' · ')

const bays = computed(() => (ship.value && fit.value ? openBays(ship.value, fit.value) : 0))
// Losing a bay, such as by removing Converted Hangar, takes its fighters with it.
watch(bays, (count) => {
  if (fit.value && fit.value.wings.length > count) fit.value.wings.length = count
})
const wingChoices = computed(() =>
  wings
    .filter((w) => !w.builtInOnly && (showHidden.value || !w.hidden || fit.value.wings.includes(w.id)))
    .map((w) => ({
      value: w.id,
      title: w.name,
      subtitle: [w.role, w.craft && `${w.craft} craft`].filter(Boolean).join(' · '),
      cost: w.stats.ordnancePoints ?? 0,
      layers: [w.sprite],
    })),
)
const setWing = (i, id) => {
  const next = Array.from({ length: bays.value }, (_, n) => fit.value.wings[n] ?? null)
  next[i] = id
  fit.value.wings = next
}

async function goToSlot(id) {
  activeSlot.value = id
  await nextTick()
  const row = document.getElementById(`slot-${id.replace(/\s/g, '-')}`)
  row?.scrollIntoView({ behavior: 'smooth', block: 'center' })
  row?.querySelector('input')?.focus({ preventScroll: true })
}

const setTitle = () => (document.title = `${ship.value ? `${ship.value.name} Fitting` : 'Fitting Planner'} · ${APP_NAME}`)
watch(ship, () => ((activeSlot.value = null), setTitle()), { immediate: true })
onActivated(setTitle)
</script>

<template>
  <div class="page">
    <h1 class="text-headline-small mb-4">Fitting Planner</h1>

    <div class="layout" :class="{ choosing: !ship }">
      <aside class="side">
        <v-autocomplete :model-value="ship ? slug : null" :items="shipChoices" label="Ship" placeholder="Choose a ship" persistent-placeholder @click="selectText" @focusin="selectText" @update:model-value="chooseShip" />
        <v-switch v-model="showHidden" class="mt-2" label="Include Hidden Codex Items (Spoilers)" />

        <template v-if="ship">
          <ShipSlotMap class="mt-3" :ship="ship" :filled="fit.weapons" :active="activeSlot" @pick="goToSlot" />
          <p class="mt-3">
            <span class="text-title-medium">{{ ship.name }}</span>
            <span class="muted"> · {{ ship.designation }} · </span>
            <router-link :to="shipPath(ship)" class="link">Ship page</router-link>
          </p>

          <section class="mt-4" aria-label="Ordnance points">
            <div class="between">
              <h2 class="text-title-medium">Ordnance Points</h2>
              <span class="num" :class="{ over: left < 0 }">{{ points.total }} / {{ ship.stats.ordnancePoints }}</span>
            </div>
            <v-progress-linear class="my-2" :model-value="(points.total / ship.stats.ordnancePoints) * 100" :color="left < 0 ? 'error' : 'primary'" height="8" rounded aria-hidden="true" />
            <p class="text-body-medium" :class="left < 0 ? 'over' : 'muted'">{{ left < 0 ? `${-left} over budget` : `${left} left` }}</p>
          </section>

          <section class="mt-5" aria-label="Flux">
            <h2 class="text-title-medium mb-2">Flux</h2>
            <FluxInput v-for="[key, name] in [['capacitors', 'Capacitors'], ['vents', 'Vents']]" :key="`${ship.id} ${key}`" v-model="fit[key]" :label="name" :max="maxFlux" :limit="fluxLimit(ship, fit, key)" />
            <dl>
              <div class="between"><dt class="muted">Flux Capacity</dt><dd class="num">{{ flux.capacity.toLocaleString() }}</dd></div>
              <div class="between"><dt class="muted">Flux Dissipation</dt><dd class="num">{{ perSecond(flux.dissipation) }}</dd></div>
            </dl>

            <h3 class="text-title-small mt-4">{{ buildUp.shields ? 'Shields Up, All Weapons Firing' : 'All Weapons Firing' }}</h3>
            <dl class="firing">
              <div v-if="buildUp.shields" class="between"><dt class="muted">Flux from Shields</dt><dd class="num">{{ perSecond(buildUp.shields) }}</dd></div>
              <div class="between"><dt class="muted">Flux from Weapons</dt><dd class="num">{{ perSecond(buildUp.weapons) }}</dd></div>
              <div class="between total"><dt>Flux Build-Up</dt><dd class="num" :class="{ rising: buildUp.net > 0 }">{{ signed(buildUp.net) }}</dd></div>
              <div v-if="Math.round(buildUp.net) !== Math.round(buildUp.sustainedNet)" class="between"><dt class="muted">After Charges Run Out</dt><dd class="num">{{ signed(buildUp.sustainedNet) }}</dd></div>
              <div class="between"><dt class="muted">Time to Full Flux</dt><dd class="num">{{ timeToFull }}</dd></div>
            </dl>
            <p class="muted text-body-small mt-1">Averages after dissipation, before any effects from hullmods{{ buildUp.shields ? ' or damage to the shields' : '' }}.</p>
          </section>
        </template>
      </aside>

      <div v-if="!ship" class="empty">
        <h2 class="text-title-large">{{ slug ? 'Ship not found' : 'Which ship are you fitting?' }}</h2>
        <p class="muted">{{ slug ? 'There’s no ship at this address. Choose one from the list instead.' : 'Choose a ship to fit its weapons, fighters and hullmods.' }}</p>
        <div class="actions start mt-4">
          <v-btn to="/fittings" variant="tonal" color="primary">Fittings</v-btn>
          <v-btn variant="text" color="primary" :prepend-icon="mdiImport" @click="importing = true">Import</v-btn>
        </div>
      </div>

      <div v-else class="main">
        <div class="actions">
          <v-autocomplete v-if="presets.length" :key="ship.id" :items="presets" label="Load Preset" placeholder="Choose a loadout from the game" persistent-placeholder density="compact" class="preset" @click="selectText" @focusin="selectText" @update:model-value="loadPreset" />
          <v-btn variant="tonal" color="primary" :prepend-icon="mdiContentSaveOutline" @click="saving = true">Save</v-btn>
          <v-btn variant="text" color="primary" :prepend-icon="mdiPlaylistPlus" @click="addToFleet">Add to Fleet</v-btn>
          <v-btn variant="text" color="primary" :prepend-icon="mdiExportVariant" @click="exporting = true">Export</v-btn>
          <v-btn variant="text" color="primary" :prepend-icon="mdiImport" @click="importing = true">Import</v-btn>
          <v-btn variant="text" color="primary" @click="replaceFit(emptyFit(), 'Cleared the fitting.')">Clear Fitting</v-btn>
        </div>
        <p class="muted text-body-medium mb-5">
          <template v-if="savedAs">{{ unchanged ? `Saved as “${savedAs.name}”.` : `Unsaved changes to “${savedAs.name}”.` }}</template>
          <template v-else>Not saved yet.</template>
          <router-link to="/fittings" class="link ml-1">View Fittings</router-link>
        </p>

        <v-alert v-if="isOtherVersion(fit)" color="secondary" :icon="mdiAlertOutline" variant="tonal" class="mb-6" role="status">
          This fitting was made for Starsector {{ fit.gameVersion }}, and you have {{ startup.gameVersion }}. Costs and stats may have changed, and anything no longer in the game is left
          out. When you’re happy with it, save it to mark it as up to date.
        </v-alert>

        <v-alert v-if="problems.length" type="error" variant="tonal" class="mb-6" role="status">
          <p v-for="p in problems" :key="p">{{ p }}</p>
        </v-alert>

        <section class="mb-8" aria-label="Weapons">
          <h2 class="text-title-large mb-3">Weapons</h2>
          <p v-if="!ship.slots.length" class="muted">This ship has no weapon mounts to fill.</p>
          <div v-for="(slot, i) in ship.slots" :id="`slot-${slot.id.replace(/\s/g, '-')}`" :key="slot.id" v-item-info="weaponInfo(fit.weapons[slot.id])" class="slot" @focusin="activeSlot = slot.id">
            <span class="number num">{{ i + 1 }}</span>
            <ItemImage :layers="[weaponById.get(fit.weapons[slot.id])?.sprite, weaponById.get(fit.weapons[slot.id])?.gunSprite]" :size="44" />
            <div class="what">
              <div>{{ slotLabel(slot) }}</div>
              <div class="muted text-body-small">{{ slotNote(slot) }}</div>
            </div>
            <ItemSelect class="pick" :model-value="fit.weapons[slot.id] ?? null" :items="choicesFor(slot)" :label="`Mount ${i + 1}`" :info="weaponInfo" @update:model-value="(id) => setWeapon(slot, id)" />
            <span class="cost num text-body-medium">{{ fit.weapons[slot.id] ? `${weaponCost(ship, fit, weaponById.get(fit.weapons[slot.id]))} OP` : '' }}</span>
            <v-btn
              :style="{ visibility: fit.weapons[slot.id] && twins(slot).length ? 'visible' : 'hidden' }"
              :icon="mdiContentCopy"
              variant="text"
              size="small"
              :title="`Copy to all ${slotLabel(slot)} mounts`"
              :aria-label="`Copy to all ${slotLabel(slot)} mounts`"
              @click="copyToTwins(slot)"
            />
          </div>
          <p v-if="ship.weapons.length" class="muted text-body-medium mt-3">Built into the ship: {{ ship.weapons.join(', ') }}.</p>
        </section>

        <section v-if="bays || ship.wings.length" class="mb-8" aria-label="Fighters">
          <h2 class="text-title-large mb-3">Fighters</h2>
          <div v-for="i in bays" :key="i" v-item-info="wingInfo(fit.wings[i - 1])" class="slot">
            <span class="number num">{{ i }}</span>
            <ItemImage :layers="[wingById.get(fit.wings[i - 1])?.sprite]" :size="44" />
            <div class="what">Fighter Bay</div>
            <ItemSelect class="pick" :model-value="fit.wings[i - 1] ?? null" :items="wingChoices" :label="`Bay ${i}`" :info="wingInfo" @update:model-value="(id) => setWing(i - 1, id)" />
            <span class="cost num text-body-medium">{{ fit.wings[i - 1] ? `${wingById.get(fit.wings[i - 1]).stats.ordnancePoints ?? 0} OP` : '' }}</span>
          </div>
          <p v-if="ship.wings.length" class="muted text-body-medium mt-3">Built into the ship: {{ ship.wings.map((w) => w.name).join(', ') }}.</p>
        </section>

        <FittingHullmods v-model="fit" :ship="ship" :show-hidden="showHidden" />
      </div>
    </div>

    <SaveFittingDialog v-if="ship" v-model="saving" :ship="ship" :fit="fit" :reason="savingForFleet ? 'Save this fitting first, then choose a fleet for it.' : undefined" @saved="onSaved" />
    <AddToFleetDialog v-model="addingToFleet" :fitting="forFleet" @added="onAddedToFleet" />
    <ExportFittingsDialog v-if="ship" v-model="exporting" :fittings="[{ name: fit.name || `${ship.name} Fitting`, shipId: ship.id, fit }]" />
    <ImportFittingsDialog v-model="importing" @imported="onImported" />
    <NoticeBar v-model="notice" />
  </div>
</template>

<style scoped>
.page { max-width: 1400px; margin: 0 auto; padding: 24px 24px 48px; }
.layout { display: grid; grid-template-columns: 380px minmax(0, 1fr); gap: 32px; }
.side { position: sticky; top: calc(var(--v-layout-top) + 16px); align-self: start; max-height: calc(100vh - var(--v-layout-top) - 32px); overflow-y: auto; padding: 6px 8px 6px 0; }
.between { display: flex; justify-content: space-between; gap: 12px; }
.over { color: rgb(var(--v-theme-error)); font-weight: 500; }
.link { color: rgb(var(--v-theme-primary)); }
dl { margin: 10px 0 0; }
dd { margin: 0; }
.firing { margin-top: 4px; }
.total { font-weight: 500; }
.rising { color: rgb(var(--v-theme-secondary)); }
.actions { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; margin-bottom: 10px; }
.start { justify-content: center; }
.preset { flex: 0 1 360px; min-width: 220px; }
.slot { display: grid; grid-template-columns: 24px 44px minmax(150px, 220px) minmax(180px, 1fr) 52px 40px; gap: 6px 12px; align-items: center; padding: 9px 0; border-bottom: 1px solid rgba(var(--v-theme-surface-variant), 0.5); scroll-margin: 100px; }
.number { color: rgb(var(--v-theme-on-surface-variant)); text-align: right; }
.cost { text-align: right; }
.empty { padding: 12vh 16px; text-align: center; }
@media (max-width: 960px) {
  .page { padding: 16px 16px 40px; }
  .layout { grid-template-columns: minmax(0, 1fr); }
  .side { position: static; max-height: none; padding-right: 0; }
  .empty { padding: 32px 16px; }
}
@media (max-width: 720px) {
  .slot { grid-template-columns: 20px 44px minmax(0, 1fr) 52px 40px; }
  .pick { grid-column: 1 / -1; grid-row: 2; }
}
</style>
