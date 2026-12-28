<script setup>
import { mdiUpdate } from '@mdi/js'
import { useUpdaterStore } from '../stores/updater.js'

// Offers a newer version at the top of the window.
const updater = useUpdaterStore()
</script>

<template>
  <div
    v-if="updater.update && !updater.hidden"
    class="bar"
    role="status"
  >
    <v-icon
      :icon="mdiUpdate"
      color="primary"
    />
    <p class="text">
      <template v-if="updater.status === 'downloading'"
        >Downloading version {{ updater.update.version
        }}{{ updater.progress == null ? '' : `: ${updater.progress}%` }}</template
      >
      <template v-else-if="updater.status === 'installing'"
        >Installing version {{ updater.update.version }}. The app will restart.</template
      >
      <template v-else-if="updater.error">{{ updater.error }}</template>
      <template v-else>Version {{ updater.update.version }} is available.</template>
    </p>
    <template v-if="!updater.busy">
      <v-btn
        variant="text"
        size="small"
        @click="updater.hide"
        >Later</v-btn
      >
      <v-btn
        variant="tonal"
        color="primary"
        size="small"
        @click="updater.install"
        >{{ updater.error ? 'Try Again' : 'Update' }}</v-btn
      >
    </template>
    <v-progress-linear
      v-else
      class="progress"
      color="primary"
      :model-value="updater.progress ?? 0"
      :indeterminate="updater.progress == null || updater.status === 'installing'"
      aria-hidden="true"
    />
  </div>
</template>

<style scoped>
.bar {
  position: relative;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 12px;
  min-height: 48px;
  padding: 8px 24px;
  background: rgb(var(--v-theme-surface));
  border-bottom: 1px solid rgba(var(--v-theme-surface-variant), 0.6);
}
.text {
  flex: 1;
  min-width: 200px;
}
.bar .progress {
  position: absolute;
  inset: auto 0 0;
}
</style>
