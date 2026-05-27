<template>
  <div class="space-y-4">
    <div class="flex items-center gap-3">
      <button @click="$router.back()"
        class="p-1 rounded transition-colors"
        :style="{ color: 'var(--text-secondary)' }">
        <svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M19 12H5M12 19l-7-7 7-7"/>
        </svg>
      </button>
      <h2 class="text-xl font-semibold" :style="{ color: 'var(--text-primary)' }">{{ typeName }}</h2>
    </div>

    <!-- Unchecked messages -->
    <div v-if="activeMessages.length > 0">
      <h3 class="text-sm font-medium mb-2" :style="{ color: 'var(--text-secondary)' }">{{ $t('messages.unchecked') }}</h3>
      <div class="space-y-2">
        <div v-for="msg in activeMessages" :key="msg.id"
          class="rounded-lg p-3 border flex items-start gap-3 transition-all duration-300"
          :class="{ 'opacity-0 scale-95': fadingIds.has(msg.id!) }"
          :style="{ backgroundColor: 'var(--bg-secondary)', borderColor: 'var(--border)' }">
          <button @click="toggleCheck(msg)"
            class="mt-0.5 w-5 h-5 rounded-full border-2 flex-shrink-0 flex items-center justify-center transition-all"
            :style="{ borderColor: 'var(--accent)' }">
          </button>
          <div class="flex-1 min-w-0">
            <div class="flex items-center gap-2">
              <span class="text-sm font-medium" :style="{ color: 'var(--text-primary)' }">{{ msg.sender }}</span>
              <span v-if="msg.appName"
                class="text-xs px-1.5 py-0.5 rounded"
                :style="{ backgroundColor: 'var(--bg-tertiary)', color: 'var(--text-muted)' }">
                {{ msg.appName }}
              </span>
            </div>
            <p class="mt-1 text-sm" :style="{ color: 'var(--text-secondary)' }">{{ msg.body }}</p>
            <p v-if="msg.extractedCode" class="mt-1 text-sm font-mono" :style="{ color: 'var(--green)' }">
              {{ $t('messages.code') }}: {{ msg.extractedCode }}
            </p>
            <span class="text-xs mt-1 block" :style="{ color: 'var(--text-muted)' }">{{ formatTime(msg.receivedAt) }}</span>
          </div>
        </div>
      </div>
    </div>

    <!-- Checked / history -->
    <div v-if="checkedMessages.length > 0" class="mt-4">
      <h3 class="text-sm font-medium mb-2" :style="{ color: 'var(--text-secondary)' }">{{ $t('messages.history') }}</h3>
      <div class="space-y-2">
        <div v-for="msg in checkedMessages" :key="msg.id"
          class="rounded-lg p-3 border flex items-start gap-3 transition-all duration-300"
          :class="{ 'opacity-0 scale-95': fadingIds.has(msg.id!) }"
          :style="{ backgroundColor: 'var(--bg-tertiary)', borderColor: 'var(--border)' }">
          <button @click="uncheck(msg)"
            class="mt-0.5 w-5 h-5 rounded-full flex-shrink-0 flex items-center justify-center transition-all"
            :style="{ backgroundColor: 'var(--accent)' }">
            <svg xmlns="http://www.w3.org/2000/svg" class="h-3 w-3 text-white" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3">
              <path d="M5 13l4 4L19 7"/>
            </svg>
          </button>
          <div class="flex-1 min-w-0">
            <span class="text-sm font-medium line-through" :style="{ color: 'var(--text-muted)' }">{{ msg.sender }}</span>
            <p class="mt-1 text-sm line-through" :style="{ color: 'var(--text-muted)' }">{{ msg.body }}</p>
            <span class="text-xs mt-1 block" :style="{ color: 'var(--text-muted)' }">{{ formatTime(msg.receivedAt) }}</span>
          </div>
        </div>
      </div>
    </div>

    <div v-if="messages.length === 0" class="text-center py-12" :style="{ color: 'var(--text-secondary)' }">
      {{ $t('messages.emptyForType') }}
    </div>
  </div>
</template>

<script setup lang="ts">
import { useRoute } from 'vue-router'
import type { Message } from '../types'
import { ref, computed, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const route = useRoute()
const messages = ref<Message[]>([])
const fadingIds = ref<Set<number>>(new Set())

const typeName = computed(() => decodeURIComponent(route.params.type as string))

const activeMessages = computed(() =>
  messages.value.filter(m => !m.isRead && !fadingIds.value.has(m.id!))
)

const checkedMessages = computed(() =>
  messages.value.filter(m => m.isRead)
)

function formatTime(ts: number) {
  return new Date(ts * 1000).toLocaleString()
}

function toggleCheck(msg: Message) {
  fadingIds.value.add(msg.id!)
  msg.isRead = true
  setTimeout(() => fadingIds.value.delete(msg.id!), 350)
}

function uncheck(msg: Message) {
  fadingIds.value.add(msg.id!)
  msg.isRead = false
  setTimeout(() => fadingIds.value.delete(msg.id!), 350)
}

onMounted(async () => {
  try {
    const result: Message[] = await invoke('get_messages_by_type', {
      messageType: typeName.value,
      limit: 100,
    })
    messages.value = result.map(m => ({ ...m, isRead: m.isRead || false }))
  } catch {
    // ignore
  }
})
</script>
