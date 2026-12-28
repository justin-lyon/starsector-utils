<script setup>
import { ref } from 'vue'
import { mdiCogOutline } from '@mdi/js'
import { APP_NAME, trayPages } from './router/index.js'
import { startup } from './utils/startup.js'
import { useUpdaterStore } from './stores/updater.js'
import ItemInfoHost from './components/ItemInfoHost.vue'
import UpdateBar from './components/UpdateBar.vue'

const trayOpen = ref(false)
useUpdaterStore().check({ quiet: true })
</script>

<template>
  <v-app @keydown.esc="trayOpen = false">
    <v-app-bar
      color="surface"
      flat
      border="b"
    >
      <v-app-bar-nav-icon
        :aria-label="trayOpen ? 'Close navigation' : 'Open navigation'"
        :aria-expanded="trayOpen"
        @click="trayOpen = !trayOpen"
      />
      <v-app-bar-title>
        <router-link
          to="/"
          class="brand"
          >{{ APP_NAME }}</router-link
        >
      </v-app-bar-title>
      <template #append>
        <span
          v-if="startup.gameVersion"
          class="muted text-body-small num mr-2"
          title="The Starsector version your data was imported from"
          >Starsector {{ startup.gameVersion }}</span
        >
        <v-btn
          to="/settings"
          :icon="mdiCogOutline"
          title="Settings"
          aria-label="Settings"
        />
      </template>
    </v-app-bar>

    <v-navigation-drawer
      v-model="trayOpen"
      temporary
      aria-label="Pages"
    >
      <v-list
        nav
        color="primary"
      >
        <v-list-item
          v-for="page in trayPages"
          :key="page.name"
          :to="page.path"
          exact
          rounded="pill"
          :prepend-icon="page.meta.icon"
          :title="page.meta.title"
        />
      </v-list>
    </v-navigation-drawer>

    <v-main>
      <UpdateBar />
      <router-view v-slot="{ Component }">
        <!-- Keeps each page as you left it, so a loaded save survives a trip to another page. -->
        <keep-alive>
          <component :is="Component" />
        </keep-alive>
      </router-view>
    </v-main>
    <ItemInfoHost />
  </v-app>
</template>

<style scoped>
.brand {
  color: inherit;
  text-decoration: none;
}
</style>
