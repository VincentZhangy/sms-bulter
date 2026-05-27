import { listen } from '@tauri-apps/api/event'
import { invoke } from '@tauri-apps/api/core'
import { useMessageStore } from '../stores/message'

export function useSmsListener() {
  const messageStore = useMessageStore()

  const startListening = async () => {
    await listen<{ sender: string; body: string }>('new-sms-notification', async (event) => {
      const { sender, body } = event.payload
      try {
        const result = await invoke('process_sms', {
          sender,
          body,
        })
        messageStore.addMessage(result as any)
      } catch (err) {
        console.error('Failed to process SMS:', err)
      }
    })
  }

  return { startListening }
}
