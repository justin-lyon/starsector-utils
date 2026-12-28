<script setup>
import { ref } from 'vue'
import { UPDATES_ON, appVersion } from '../api/backend.js'
import { useUpdaterStore } from '../stores/updater.js'
import { logError } from '../utils/log.js'

const updater = useUpdaterStore()
const version = ref('')
appVersion().then(
  (v) => (version.value = v),
  (err) => logError('Couldn’t tell the app’s version', err),
)
</script>

<template>
  <div>
    <p class="muted mb-4">
      You have version {{ version }}. The app looks for a new one on GitHub each time it opens, and
      asks before installing it.
    </p>
    <v-btn
      variant="tonal"
      color="primary"
      :disabled="!UPDATES_ON || updater.busy"
      :loading="updater.status === 'checking'"
      @click="updater.check()"
      >Check for Updates</v-btn
    >
    <p
      class="mt-3"
      role="status"
    >
      <span
        v-if="!UPDATES_ON"
        class="muted"
        >Updates are off while developing.</span
      >
      <span
        v-else-if="updater.error"
        class="error"
        >{{ updater.error }}</span
      >
      <template v-else-if="updater.update"
        >Version {{ updater.update.version }} is available. Choose Update at the top of the
        window.</template
      >
      <template v-else-if="updater.status === 'current'">You have the latest version.</template>
    </p>
  </div>
</template>

<style scoped>
.error {
  color: rgb(var(--v-theme-error));
}
</style>
