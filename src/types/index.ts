export interface Rule {
  id?: number
  name: string
  senderPattern: string
  contentPattern: string
  patternType: 'contains' | 'starts_with' | 'regex' | 'wildcard'
  category: string
  priority: number
  enabled: boolean
  extractRegex?: string
}

export interface SmsMessage {
  id?: number
  sender: string
  body: string
  category?: string
  extractedCode?: string
  receivedAt: number
  isRead: boolean
}
