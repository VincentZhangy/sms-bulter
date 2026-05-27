<template>
  <div class="min-h-screen bg-gray-50 dark:bg-gray-900">
    <nav class="bg-white dark:bg-gray-800 border-b border-gray-200 dark:border-gray-700 px-4 py-3 flex items-center justify-between">
      <h1 class="text-lg font-semibold text-gray-900 dark:text-white">SMS Butler</h1>
      <div class="flex gap-2">
        <router-link v-for="tab in tabs" :key="tab.path" :to="tab.path"
          class="px-3 py-1.5 rounded-md text-sm font-medium transition-colors"
          :class="route.path === tab.path
            ? 'bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-200'
            : 'text-gray-600 hover:bg-gray-100 dark:text-gray-300 dark:hover:bg-gray-700'">
          {{ tab.label }}
        </router-link>
      </div>
    </nav>
    <main class="p-4">
      <router-view />
    </main>
  </div>
</template>

<script setup lang="ts">
import { useRoute } from 'vue-router'

const route = useRoute()
const tabs = [
  { path: '/', label: 'Messages' },
  { path: '/rules', label: 'Rules' },
  { path: '/settings', label: 'Settings' },
]
</script>
