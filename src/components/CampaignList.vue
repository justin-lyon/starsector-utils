<script setup>
import { onActivated, onMounted, ref } from 'vue'
import { mdiChevronRight } from '@mdi/js'
import { listCampaigns, readCampaign } from '../api/backend.js'
import { campaignList, prepareCampaign } from '../utils/campaigns.js'

// The campaigns in the Starsector folder. Emits `opened` with the one the player chooses.
const emit = defineEmits(['opened'])

const campaigns = ref(null)
const opening = ref(null)
const error = ref('')

async function refresh() {
  try {
    campaigns.value = campaignList(await listCampaigns())
    error.value = ''
  } catch (err) {
    campaigns.value = []
    error.value = err.message
  }
}
onMounted(refresh)
// Coming back to the page picks up anything saved in the game since.
onActivated(refresh)

async function open(id) {
  if (opening.value) return
  opening.value = id
  error.value = ''
  try {
    emit('opened', prepareCampaign(await readCampaign(id)))
  } catch (err) {
    error.value = err.message
  } finally {
    opening.value = null
  }
}

const savedDate = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' })
</script>

<template>
  <div class="page">
    <h1 class="text-headline-small mb-1">Planet Search</h1>
    <p class="muted mb-6">Choose a campaign, then describe the planets you want.</p>

    <v-alert
      v-if="error"
      type="error"
      variant="tonal"
      class="mb-4"
      role="alert"
      >{{ error }}</v-alert
    >

    <v-progress-circular
      v-if="!campaigns"
      indeterminate
      color="primary"
      aria-label="Loading campaigns"
    />
    <p
      v-else-if="!campaigns.length && !error"
      class="muted"
    >
      There are no campaigns in your Starsector folder yet. Save one in the game and it’ll appear
      here.
    </p>
    <ul
      v-else
      class="list"
    >
      <li
        v-for="c in campaigns"
        :key="c.id"
      >
        <button
          type="button"
          class="campaign"
          :disabled="Boolean(opening)"
          @click="open(c.id)"
        >
          <span class="text">
            <span class="text-title-medium">{{ c.name }}</span>
            <span class="muted text-body-medium">{{ c.details }}</span>
          </span>
          <span class="muted text-body-medium date">{{ savedDate.format(c.savedAt) }}</span>
          <v-progress-circular
            v-if="opening === c.id"
            indeterminate
            color="primary"
            size="24"
            width="3"
            aria-label="Opening"
          />
          <v-icon
            v-else
            :icon="mdiChevronRight"
            class="muted"
          />
        </button>
      </li>
    </ul>
    <v-btn
      v-if="error && !campaigns?.length"
      to="/settings"
      variant="tonal"
      color="primary"
      >Open Settings</v-btn
    >
  </div>
</template>

<style scoped>
.page {
  max-width: 760px;
  margin: 0 auto;
  padding: 24px 24px 48px;
}
.list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 8px;
}
.campaign {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 16px;
  width: 100%;
  padding: 14px 16px 14px 20px;
  border: 1px solid transparent;
  border-radius: 16px;
  background: rgb(var(--v-theme-surface));
  color: inherit;
  font: inherit;
  text-align: left;
  cursor: pointer;
}
.campaign:hover:not(:disabled) {
  border-color: rgb(var(--v-theme-surface-variant));
}
.campaign:disabled {
  cursor: progress;
}
.campaign:focus-visible {
  outline: 2px solid rgb(var(--v-theme-primary));
  outline-offset: 2px;
}
.text {
  display: grid;
  flex: 1 1 220px;
  min-width: 0;
}
</style>
