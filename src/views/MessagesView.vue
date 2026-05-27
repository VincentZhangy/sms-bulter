<template>
  <div class="space-y-4">
    <div class="flex items-center justify-between">
      <h2 class="text-xl font-semibold" :style="{ color: 'var(--text-primary)' }">{{ $t('messages.title') }}</h2>
      <span class="text-sm" :style="{ color: 'var(--text-secondary)' }">{{ $t('messages.todaySummary') }}</span>
    </div>

    <!-- Message type cards (from rules) -->
    <div class="grid grid-cols-2 md:grid-cols-3 gap-3">
      <button v-for="typeInfo in typeCards" :key="typeInfo.name"
        @click="goToType(typeInfo.name)"
        class="rounded-lg p-4 border text-left transition-all hover:shadow-md"
        :style="{ backgroundColor: 'var(--bg-secondary)', borderColor: 'var(--border)' }">
        <div class="text-2xl mb-2">{{ typeInfo.icon }}</div>
        <div class="font-medium text-sm truncate" :style="{ color: 'var(--text-primary)' }" :title="typeInfo.name">{{ typeInfo.name }}</div>
        <div class="text-xs mt-1" :style="{ color: 'var(--text-secondary)' }">
          {{ typeInfo.count > 0 ? $t('messages.typeCount', { count: typeInfo.count }) : $t('messages.noMessages') }}
        </div>
      </button>
    </div>

    <!-- Unchecked messages (active list) -->
    <div v-if="uncheckedMessages.length > 0" class="mt-4">
      <h3 class="text-sm font-medium mb-2" :style="{ color: 'var(--text-secondary)' }">{{ $t('messages.unchecked') }}</h3>
      <div class="space-y-2">
        <div v-for="msg in uncheckedMessages" :key="msg.id"
          class="rounded-lg p-3 border flex items-start gap-3 transition-all duration-300"
          :class="{ 'opacity-0 scale-95': msg.fading }"
          :style="{ backgroundColor: 'var(--bg-secondary)', borderColor: 'var(--border)' }">
          <button @click="toggleCheck(msg)"
            class="mt-0.5 w-5 h-5 rounded-full border-2 flex-shrink-0 flex items-center justify-center transition-all"
            :style="{ borderColor: 'var(--accent)' }">
          </button>
          <div class="flex-1 min-w-0">
            <div class="flex items-center gap-2">
              <span class="text-sm font-medium" :style="{ color: 'var(--text-primary)' }">{{ msg.sender }}</span>
              <span v-if="msg.messageType"
                class="px-1.5 py-0.5 text-xs rounded truncate max-w-[100px]"
                :style="{ backgroundColor: 'var(--accent-light)', color: 'var(--accent-text)' }"
                :title="msg.messageType">
                {{ msg.messageType }}
              </span>
            </div>
            <p class="mt-1 text-sm" :style="{ color: 'var(--text-secondary)' }">{{ msg.body }}</p>
            <span class="text-xs mt-1 block" :style="{ color: 'var(--text-muted)' }">{{ formatTime(msg.receivedAt) }}</span>
          </div>
        </div>
      </div>
    </div>

    <div v-else class="text-center py-12" :style="{ color: 'var(--text-secondary)' }">
      {{ $t('messages.empty') }}
    </div>
  </div>
</template>

<script setup lang="ts">
import { useMessageStore } from '../stores/message'
import { storeToRefs } from 'pinia'
import { useRouter } from 'vue-router'
import type { Message } from '../types'
import { ref, computed, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const messageStore = useMessageStore()
const { messages } = storeToRefs(messageStore)
const router = useRouter()

const fadingIds = ref<Set<number>>(new Set())
const ruleNames = ref<string[]>([])

const uncheckedMessages = computed(() =>
  messages.value
    .filter(m => !m.isRead && !fadingIds.value.has(m.id!))
    .sort((a, b) => b.receivedAt - a.receivedAt)
)

const typeIcons: Record<string, string> = {
  '取件码通知': '📦',
  '验证码': '🔐',
  '支付宝通知': '💳',
  '微信支付通知': '💰',
  '银行通知': '🏦',
  '物流通知': '🚚',
  '营销推广': '📢',
  '其他': '📋',
}

const typeCards = computed(() => {
  const types = ruleNames.value.length > 0 ? ruleNames.value : messageStore.typeLabels
  return types.map(name => ({
    name,
    count: messageStore.typeCounts[name] || 0,
    icon: typeIcons[name] || '📋',
  }))
})

function formatTime(ts: number) {
  return new Date(ts * 1000).toLocaleTimeString()
}

function goToType(name: string) {
  router.push({ name: 'messages-by-type', params: { type: encodeURIComponent(name) } })
}

function toggleCheck(msg: Message & { fading?: boolean }) {
  if (!msg.isRead) {
    fadingIds.value.add(msg.id!)
    msg.fading = true
    msg.isRead = true
    setTimeout(() => {
      fadingIds.value.delete(msg.id!)
    }, 350)
  }
}

onMounted(async () => {
  try {
    const loaded: Message[] = await invoke('get_messages', { limit: 100 })
    messages.value = loaded.map(m => ({ ...m, isRead: m.isRead || false }))
  } catch {
    // ignore
  }
  try {
    const counts: [string, number][] = await invoke('get_message_type_counts_today')
    messageStore.setTypeCounts(counts)
  } catch {
    // ignore
  }
  try {
    const types: string[] = await invoke('get_all_message_types')
    messageStore.setTypeLabels(types)
    ruleNames.value = types
  } catch {
    // ignore
  }
})
</script>
