<script setup>
import { ref } from 'vue'
import { UPDATES_ON, appVersion } from '../api/backend.js'
import { useUpdater } from '../composables/useUpdater.js'
import { logError } from '../utils/log.js'

const { update, status, error, busy, check } = useUpdater()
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
      :disabled="!UPDATES_ON || busy"
      :loading="status === 'checking'"
      @click="check()"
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
        v-else-if="error"
        class="error"
        >{{ error }}</span
      >
      <template v-else-if="update"
        >Version {{ update.version }} is available. Choose Update at the top of the
        window.</template
      >
      <template v-else-if="status === 'current'">You have the latest version.</template>
    </p>
  </div>
</template>

<style scoped>
.error {
  color: rgb(var(--v-theme-error));
}
</style>
