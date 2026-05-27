import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { Rule } from '../types'

export const useRuleStore = defineStore('rules', () => {
  const rules = ref<Rule[]>([])
  const loading = ref(false)

  return { rules, loading }
})
