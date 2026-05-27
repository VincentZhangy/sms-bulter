<template>
  <div class="space-y-4">
    <div class="flex items-center justify-between">
      <h2 class="text-xl font-semibold text-gray-900 dark:text-white">Today's Messages</h2>
      <span class="text-sm text-gray-500">{{ messages.length }} messages</span>
    </div>

    <div v-if="messages.length === 0" class="text-center py-12 text-gray-500">
      No messages yet. Waiting for SMS notifications...
    </div>

    <div v-else class="space-y-2">
      <div v-for="msg in messages" :key="msg.id"
        class="bg-white dark:bg-gray-800 rounded-lg p-4 border border-gray-200 dark:border-gray-700 shadow-sm">
        <div class="flex items-start justify-between">
          <div class="flex-1">
            <div class="flex items-center gap-2">
              <span class="font-medium text-gray-900 dark:text-white">{{ msg.sender }}</span>
              <span v-if="msg.category"
                class="px-2 py-0.5 text-xs rounded-full bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-200">
                {{ msg.category }}
              </span>
            </div>
            <p class="mt-1 text-sm text-gray-600 dark:text-gray-300">{{ msg.body }}</p>
            <p v-if="msg.extractedCode" class="mt-1 text-sm font-mono text-green-600 dark:text-green-400">
              Code: {{ msg.extractedCode }}
            </p>
          </div>
          <span class="text-xs text-gray-400">{{ formatTime(msg.receivedAt) }}</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useMessageStore } from '../stores/message'
import { storeToRefs } from 'pinia'

const messageStore = useMessageStore()
const { messages } = storeToRefs(messageStore)

function formatTime(ts: number) {
  return new Date(ts * 1000).toLocaleTimeString()
}
</script>
