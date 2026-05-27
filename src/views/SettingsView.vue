<template>
  <div class="space-y-4">
    <h2 class="text-xl font-semibold text-gray-900 dark:text-white">Settings</h2>

    <div class="bg-white dark:bg-gray-800 rounded-lg p-4 border border-gray-200 dark:border-gray-700">
      <h3 class="font-medium text-gray-900 dark:text-white mb-2">Notification Listener</h3>
      <p class="text-sm text-gray-600 dark:text-gray-300 mb-3">
        This app uses Android's Notification Listener Service to capture SMS notifications.
        You need to grant notification access permission in system settings.
      </p>
      <button @click="requestNotificationPermission"
        class="px-3 py-1.5 bg-blue-600 text-white text-sm rounded-md hover:bg-blue-700 transition-colors">
        Open Notification Access Settings
      </button>
    </div>

    <div class="bg-white dark:bg-gray-800 rounded-lg p-4 border border-gray-200 dark:border-gray-700">
      <h3 class="font-medium text-gray-900 dark:text-white mb-2">Privacy</h3>
      <p class="text-sm text-gray-600 dark:text-gray-300">
        All data is stored locally on your device. No data is uploaded to any server.
        SMS messages and rules are stored in a local SQLite database.
      </p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

async function requestNotificationPermission() {
  try {
    await invoke('open_notification_listener_settings')
  } catch (err) {
    console.error('Failed to open settings:', err)
  }
}
</script>
