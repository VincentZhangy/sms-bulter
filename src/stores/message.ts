import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { Message } from '../types'

export const useMessageStore = defineStore('messages', () => {
  const messages = ref<Message[]>([])
  const loading = ref(false)
  const typeCounts = ref<Record<string, number>>({})
  const typeLabels = ref<string[]>([])

  function addMessage(msg: Message) {
    messages.value.unshift(msg)
    if (msg.messageType) {
      typeCounts.value[msg.messageType] = (typeCounts.value[msg.messageType] || 0) + 1
    }
  }

  function setTypeCounts(counts: [string, number][]) {
    typeCounts.value = {}
    for (const [type, count] of counts) {
      typeCounts.value[type] = count
    }
  }

  function setTypeLabels(labels: string[]) {
    typeLabels.value = labels
  }

  function markAsRead(id: number) {
    const msg = messages.value.find(m => m.id === id)
    if (msg) msg.isRead = true
  }

  function clearMessages() {
    messages.value = []
  }

  function getMessagesByType(type: string) {
    return messages.value.filter(m => m.messageType === type)
  }

  return { messages, loading, typeCounts, typeLabels, addMessage, setTypeCounts, setTypeLabels, markAsRead, clearMessages, getMessagesByType }
})
