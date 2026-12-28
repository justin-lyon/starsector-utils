<script setup>
import { mdiUpdate } from '@mdi/js'
import { useUpdater } from '../composables/useUpdater.js'

// Offers a newer version at the top of the window.
const { update, status, progress, error, hidden, busy, install, hide } = useUpdater()
</script>

<template>
  <div
    v-if="update && !hidden"
    class="bar"
    role="status"
  >
    <v-icon
      :icon="mdiUpdate"
      color="primary"
    />
    <p class="text">
      <template v-if="status === 'downloading'"
        >Downloading version {{ update.version
        }}{{ progress == null ? '' : `: ${progress}%` }}</template
      >
      <template v-else-if="status === 'installing'"
        >Installing version {{ update.version }}. The app will restart.</template
      >
      <template v-else-if="error">{{ error }}</template>
      <template v-else>Version {{ update.version }} is available.</template>
    </p>
    <template v-if="!busy">
      <v-btn
        variant="text"
        size="small"
        @click="hide"
        >Later</v-btn
      >
      <v-btn
        variant="tonal"
        color="primary"
        size="small"
        @click="install"
        >{{ error ? 'Try Again' : 'Update' }}</v-btn
      >
    </template>
    <v-progress-linear
      v-else
      class="progress"
      color="primary"
      :model-value="progress ?? 0"
      :indeterminate="progress == null || status === 'installing'"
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
