import { listen } from '@tauri-apps/api/event'
import { invoke } from '@tauri-apps/api/core'
import { useMessageStore } from '../stores/message'

export function useMessageListener() {
  const messageStore = useMessageStore()

  const startListening = async () => {
    await listen<{ sender: string; body: string; source?: string; appPackage?: string; appName?: string }>('new-message-notification', async (event) => {
      const { sender, body, source, appPackage, appName } = event.payload
      try {
        const result = await invoke('process_message', {
          sender,
          body,
          source,
          appPackage,
          appName,
        })
        messageStore.addMessage(result as any)
      } catch (err) {
        console.error('Failed to process message:', err)
      }
    })
  }

  return { startListening }
}
