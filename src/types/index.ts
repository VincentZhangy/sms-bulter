export interface Rule {
  id?: number
  name: string
  keywords: string[]
  enabled: boolean
}

export interface Message {
  id?: number
  sender: string
  body: string
  messageType?: string
  source: string
  appPackage?: string
  appName?: string
  extractedCode?: string
  receivedAt: number
  isRead: boolean
}
