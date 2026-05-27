import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { SmsMessage } from '../types'

export const useMessageStore = defineStore('messages', () => {
  const messages = ref<SmsMessage[]>([])
  const loading = ref(false)

  function addMessage(msg: SmsMessage) {
    messages.value.unshift(msg)
  }

  function markAsRead(id: number) {
    const msg = messages.value.find(m => m.id === id)
    if (msg) msg.isRead = true
  }

  function clearMessages() {
    messages.value = []
  }

  function getMessagesByCategory(category: string) {
    return messages.value.filter(m => m.category === category)
  }

  return { messages, loading, addMessage, markAsRead, clearMessages, getMessagesByCategory }
})
