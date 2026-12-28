<script setup>
import { onMounted, ref } from 'vue'
import { mdiCheckCircleOutline, mdiFolderOpenOutline, mdiRefresh } from '@mdi/js'
import { findInstallFolder, pickFolder, setInstallFolder } from '../api/backend.js'

// Chooses the Starsector folder and imports from it.
const props = defineProps({
  current: { type: String, default: undefined },
  // Import from the current folder straight away, such as after an app update.
  importNow: Boolean,
})

const found = ref(null)
const importing = ref(false)
const summary = ref(null)
const error = ref('')

async function use(folder) {
  error.value = ''
  importing.value = true
  try {
    summary.value = await setInstallFolder(folder)
  } catch (err) {
    error.value = err.message
  } finally {
    importing.value = false
  }
}
async function choose() {
  try {
    const folder = await pickFolder(props.current ?? found.value)
    if (folder) await use(folder)
  } catch (err) {
    error.value = err.message
  }
}
onMounted(async () => {
  if (props.importNow && props.current) await use(props.current)
  if (!props.current) found.value = await findInstallFolder().catch(() => null)
})

const counts = [
  ['ships', 'Ships'],
  ['weapons', 'Weapons'],
  ['wings', 'Fighter Wings'],
  ['hullmods', 'Hullmods'],
  ['loadouts', 'Preset Loadouts'],
  ['pictures', 'Pictures'],
]
// The pages read the game data once, when the app opens.
const reopen = () => window.location.reload()
</script>

<template>
  <div>
    <p
      v-if="current || found"
      class="folder"
    >
      <span class="muted text-body-small">{{
        current ? 'Starsector folder' : 'Found Starsector here'
      }}</span>
      <span class="path">{{ current ?? found }}</span>
    </p>
    <div class="buttons">
      <v-btn
        v-if="!current && found"
        color="primary"
        size="large"
        @click="use(found)"
        >Use This Folder</v-btn
      >
      <v-btn
        v-if="current"
        color="primary"
        size="large"
        :prepend-icon="mdiRefresh"
        @click="use(current)"
        >Refresh Game Data</v-btn
      >
      <v-btn
        :color="found && !current ? undefined : 'primary'"
        :variant="current ? 'tonal' : found ? 'text' : 'flat'"
        size="large"
        :prepend-icon="mdiFolderOpenOutline"
        @click="choose"
      >
        {{ current ? 'Change Folder' : found ? 'Choose Another' : 'Choose Folder' }}
      </v-btn>
    </div>
    <v-alert
      v-if="error"
      type="error"
      variant="tonal"
      class="mt-4"
      role="alert"
      >{{ error }}</v-alert
    >

    <v-dialog
      :model-value="importing || Boolean(summary)"
      persistent
      max-width="460"
    >
      <v-card
        rounded="xl"
        class="pa-6"
      >
        <div
          v-if="importing"
          class="busy"
          role="status"
        >
          <v-progress-circular
            indeterminate
            color="primary"
            size="48"
          />
          <p>Importing from Starsector…</p>
        </div>
        <template v-else-if="summary">
          <h2 class="text-title-large mb-4">
            <v-icon
              :icon="mdiCheckCircleOutline"
              color="primary"
              class="mr-2"
            />Import Finished
          </h2>
          <dl>
            <div
              v-for="[key, label] in counts"
              :key="key"
              class="count"
            >
              <dt class="muted">{{ label }}</dt>
              <dd class="num">{{ summary[key].toLocaleString() }}</dd>
            </div>
          </dl>
          <details
            v-if="summary.warnings.length"
            class="mt-4 text-body-medium"
          >
            <summary>
              {{ summary.warnings.length === 1 ? '1 note' : `${summary.warnings.length} notes` }}
            </summary>
            <ul class="muted text-body-small">
              <li
                v-for="w in summary.warnings"
                :key="w"
              >
                {{ w }}
              </li>
            </ul>
          </details>
          <v-btn
            color="primary"
            block
            size="large"
            class="mt-6"
            autofocus
            @click="reopen"
            >Continue</v-btn
          >
        </template>
      </v-card>
    </v-dialog>
  </div>
</template>

<style scoped>
.folder {
  display: grid;
  gap: 2px;
  margin-bottom: 16px;
  padding: 12px 16px;
  border-radius: 12px;
  background: rgb(var(--v-theme-background));
}
.path {
  overflow-wrap: anywhere;
  user-select: text;
}
.buttons {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.busy {
  display: grid;
  justify-items: center;
  gap: 16px;
  padding: 16px;
}
dl {
  margin: 0;
}
.count {
  display: flex;
  justify-content: space-between;
  padding: 4px 0;
}
dd {
  margin: 0;
}
summary {
  cursor: pointer;
}
ul {
  max-height: 30vh;
  margin: 8px 0 0;
  padding-left: 18px;
  overflow-y: auto;
  overflow-wrap: anywhere;
}
</style>
