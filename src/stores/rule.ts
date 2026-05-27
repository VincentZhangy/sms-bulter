import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { Rule } from '../types'

export const useRuleStore = defineStore('rules', () => {
  const rules = ref<Rule[]>([])
  const loading = ref(false)

  async function loadRules() {
    loading.value = true
    try {
      // TODO: invoke Rust command to load rules from SQLite
      rules.value = []
    } finally {
      loading.value = false
    }
  }

  async function saveRule(rule: Rule) {
    // TODO: invoke Rust command
    if (rule.id) {
      const idx = rules.value.findIndex(r => r.id === rule.id)
      if (idx !== -1) rules.value[idx] = rule
    } else {
      rules.value.push(rule)
    }
  }

  async function deleteRule(id: number) {
    // TODO: invoke Rust command
    rules.value = rules.value.filter(r => r.id !== id)
  }

  function reorderRules(fromIndex: number, toIndex: number) {
    const [moved] = rules.value.splice(fromIndex, 1)
    rules.value.splice(toIndex, 0, moved)
    // Update priorities
    rules.value.forEach((r, i) => r.priority = rules.value.length - i)
  }

  return { rules, loading, loadRules, saveRule, deleteRule, reorderRules }
})
