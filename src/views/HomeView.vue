<script setup>
import { APP_NAME, tools } from '../router/index.js'
</script>

<template>
  <div class="home">
    <h1 class="text-headline-large mb-2">{{ APP_NAME }}</h1>
    <p class="muted mb-8">Tools for planning your Starsector campaign.</p>

    <div class="tools">
      <v-card
        v-for="tool in tools"
        :key="tool.name"
        :to="tool.path"
        class="pa-6"
        rounded="xl"
        flat
        border
      >
        <v-icon
          :icon="tool.meta.icon"
          size="40"
          color="primary"
          class="mb-4"
        />
        <h2 class="text-title-large mb-1">{{ tool.meta.title }}</h2>
        <p class="muted text-body-medium">{{ tool.meta.description }}</p>
      </v-card>
    </div>
  </div>
</template>

<style scoped>
.home {
  max-width: 1000px;
  margin: 0 auto;
  padding: 8vh 24px 48px;
}
.tools {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
  gap: 16px;
}
</style>
