<template>
  <div class="space-y-4">
    <div class="flex items-center justify-between">
      <h2 class="text-xl font-semibold text-gray-900 dark:text-white">Rules</h2>
      <button @click="addRule"
        class="px-3 py-1.5 bg-blue-600 text-white text-sm rounded-md hover:bg-blue-700 transition-colors">
        Add Rule
      </button>
    </div>

    <div v-if="rules.length === 0" class="text-center py-12 text-gray-500">
      No rules configured. Add one to start categorizing messages.
    </div>

    <div v-else class="space-y-3">
      <div v-for="(rule, idx) in rules" :key="rule.id || idx"
        class="bg-white dark:bg-gray-800 rounded-lg p-4 border border-gray-200 dark:border-gray-700">
        <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
          <input v-model="rule.name" placeholder="Rule name"
            class="px-3 py-1.5 rounded border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white text-sm" />
          <select v-model="rule.patternType"
            class="px-3 py-1.5 rounded border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white text-sm">
            <option value="contains">contains</option>
            <option value="starts_with">starts_with</option>
            <option value="regex">regex</option>
            <option value="wildcard">wildcard</option>
          </select>
          <input v-model="rule.senderPattern" placeholder="Sender pattern"
            class="px-3 py-1.5 rounded border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white text-sm" />
          <input v-model="rule.contentPattern" placeholder="Content pattern"
            class="px-3 py-1.5 rounded border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white text-sm" />
          <input v-model="rule.category" placeholder="Category"
            class="px-3 py-1.5 rounded border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white text-sm" />
          <input v-model="rule.extractRegex" placeholder="Extract regex (optional)"
            class="px-3 py-1.5 rounded border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white text-sm" />
        </div>
        <div class="mt-3 flex gap-2">
          <button @click="saveRule(rule)"
            class="px-3 py-1 text-sm bg-green-600 text-white rounded hover:bg-green-700 transition-colors">
            Save
          </button>
          <button v-if="rule.id" @click="deleteRule(rule.id!)"
            class="px-3 py-1 text-sm bg-red-600 text-white rounded hover:bg-red-700 transition-colors">
            Delete
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useRuleStore } from '../stores/rule'
import { storeToRefs } from 'pinia'
import type { Rule } from '../types'

const ruleStore = useRuleStore()
const { rules } = storeToRefs(ruleStore)

function addRule() {
  rules.value.push({
    name: '',
    senderPattern: '',
    contentPattern: '',
    patternType: 'contains',
    category: '',
    priority: 0,
    enabled: true,
  })
}

async function saveRule(rule: Rule) {
  await ruleStore.saveRule(rule)
}

async function deleteRule(id: number) {
  await ruleStore.deleteRule(id)
}
</script>
