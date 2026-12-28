<script setup>
import { KEEP_OLD_DATA } from '../utils/startup.js'
import InstallFolder from '../components/InstallFolder.vue'

// Shown instead of the app until the game data has been imported.
// `canSkip` is true when there's older data to go on using.
defineProps({
  installFolder: { type: String, default: undefined },
  problem: { type: String, default: undefined },
  canSkip: Boolean,
})

function skip() {
  sessionStorage.setItem(KEEP_OLD_DATA, 'yes')
  window.location.reload()
}
</script>

<template>
  <v-app>
    <v-main class="setup">
      <v-card
        class="pa-8"
        rounded="xl"
        flat
        border
        max-width="620"
      >
        <h1 class="text-headline-medium mb-2">
          {{ installFolder ? 'Updating Your Game Data' : 'Welcome to Starsector Utils' }}
        </h1>
        <p class="muted mb-6">
          {{
            installFolder
              ? 'Starsector or this app has been updated, so the game’s data is copied again. Your fittings aren’t affected.'
              : 'Choose the folder where Starsector is installed. Ships, weapons, hullmods and pictures are copied from it, and the game isn’t changed. You only need to do this once.'
          }}
        </p>
        <v-alert
          v-if="problem"
          type="error"
          variant="tonal"
          class="mb-6"
          role="alert"
          >{{ problem }}</v-alert
        >
        <InstallFolder
          :current="installFolder"
          :import-now="!problem"
        />
        <v-btn
          v-if="canSkip"
          variant="text"
          color="primary"
          class="mt-4"
          @click="skip"
          >Keep Using the Old Data for Now</v-btn
        >
      </v-card>
    </v-main>
  </v-app>
</template>

<style scoped>
.setup {
  display: grid;
  place-items: center;
  padding: 24px;
}
</style>
