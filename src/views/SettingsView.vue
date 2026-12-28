<script setup>
import { startup } from '../utils/startup.js'
import AppUpdates from '../components/AppUpdates.vue'
import InstallFolder from '../components/InstallFolder.vue'
import OpenSourceLicenses from '../components/OpenSourceLicenses.vue'
</script>

<template>
  <div class="page">
    <h1 class="text-headline-small mb-6">Settings</h1>
    <v-card
      class="pa-6"
      rounded="xl"
      flat
      border
    >
      <h2 class="text-title-large mb-1">Starsector Data</h2>
      <p class="muted mb-4">
        Ships, weapons, hullmods and pictures are copied from this folder. The app copies them again
        by itself after a game update. Refresh them if you’ve changed or repaired the game’s files.
        Your fittings are kept.
      </p>
      <InstallFolder :current="startup.installFolder" />
    </v-card>
    <v-card
      class="pa-6 mt-4"
      rounded="xl"
      flat
      border
    >
      <h2 class="text-title-large mb-1">App Updates</h2>
      <AppUpdates />
    </v-card>
    <v-card
      class="pa-6 mt-4"
      rounded="xl"
      flat
      border
    >
      <h2 class="text-title-large mb-1">Open-Source Licenses</h2>
      <p class="muted mb-4">Starsector Utils is built with other people’s open-source libraries.</p>
      <OpenSourceLicenses />
    </v-card>
  </div>
</template>

<style scoped>
.page {
  max-width: 760px;
  margin: 0 auto;
  padding: 24px 24px 48px;
}
</style>
