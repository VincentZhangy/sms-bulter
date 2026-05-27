<template>
  <div class="space-y-4">
    <div class="flex items-center justify-between">
      <h2 class="text-xl font-semibold" style="color: var(--text-primary)">规则</h2>
      <button @click="showAddForm = true"
        class="px-3 py-1.5 text-white text-sm rounded-md"
        style="background-color: var(--accent)">
        添加规则
      </button>
    </div>

    <!-- Add form (inline) -->
    <div v-if="showAddForm"
      class="rounded-xl border p-4"
      style="background-color: var(--bg-secondary); border-color: var(--accent)">
      <h3 class="text-sm font-medium mb-3" style="color: var(--text-primary)">添加新规则</h3>

      <div class="mb-3">
        <label class="block text-sm font-medium mb-1" style="color: var(--text-secondary)">规则名称</label>
        <input
          :value="addFormName"
          @input="addFormName = ($event.target as HTMLInputElement).value"
          placeholder="如：验证码、快递通知"
          class="w-full px-3 py-1.5 rounded border text-sm"
          style="background-color: var(--bg-tertiary); border-color: var(--border); color: var(--text-primary)" />
      </div>

      <div class="mb-3">
        <label class="block text-sm font-medium mb-1" style="color: var(--text-secondary)">关键字</label>
        <div class="flex flex-wrap gap-1.5 mb-2 min-h-[28px]">
          <span v-for="(kw, i) in addFormKeywords" :key="i"
            class="inline-flex items-center gap-1 px-2 py-0.5 rounded text-sm"
            style="background-color: var(--accent-light); color: var(--accent-text)">
            {{ kw }}
            <button @click="addFormKeywords.splice(i, 1)" class="hover:opacity-70 leading-none">&times;</button>
          </span>
        </div>
        <div class="flex gap-2">
          <input
            :value="addKeywordInput"
            @input="addKeywordInput = ($event.target as HTMLInputElement).value"
            @keydown.enter.prevent="addAddKeyword"
            placeholder="输入关键字"
            class="flex-1 px-3 py-1.5 rounded border text-sm"
            style="background-color: var(--bg-tertiary); border-color: var(--border); color: var(--text-primary)" />
          <button @click="addAddKeyword"
            class="px-3 py-1.5 text-sm rounded text-white"
            style="background-color: var(--accent)">
            添加
          </button>
        </div>
      </div>

      <div class="flex gap-2 justify-end">
        <button @click="cancelAdd"
          class="px-4 py-1.5 text-sm rounded border"
          style="color: var(--text-secondary); border-color: var(--border)">
          取消
        </button>
        <button @click="doAdd"
          class="px-4 py-1.5 text-sm text-white rounded"
          :style="{ backgroundColor: canAddSave ? 'var(--green)' : 'var(--text-muted)' }"
          :disabled="!canAddSave">
          保存
        </button>
      </div>
    </div>

    <!-- Rule list -->
    <div v-if="rules.length === 0 && !showAddForm" class="text-center py-12" style="color: var(--text-secondary)">
      暂无规则，添加一条开始分类消息吧
    </div>

    <div v-else class="space-y-2">
      <div v-for="rule in rules" :key="rule.id"
        class="rounded-lg border"
        :style="{ backgroundColor: 'var(--bg-secondary)', borderColor: rule.enabled ? 'var(--border)' : 'var(--text-muted)' }">
        <!-- Inline edit form -->
        <div v-if="editingId === rule.id" class="p-4">
          <h3 class="text-sm font-medium mb-3" style="color: var(--text-primary)">编辑规则</h3>

          <div class="mb-3">
            <label class="block text-sm font-medium mb-1" style="color: var(--text-secondary)">规则名称</label>
            <input
              :value="editFormName"
              @input="editFormName = ($event.target as HTMLInputElement).value"
              placeholder="规则名称"
              class="w-full px-3 py-1.5 rounded border text-sm"
              style="background-color: var(--bg-tertiary); border-color: var(--border); color: var(--text-primary)" />
          </div>

          <div class="mb-3">
            <label class="block text-sm font-medium mb-1" style="color: var(--text-secondary)">关键字</label>
            <div class="flex flex-wrap gap-1.5 mb-2 min-h-[28px]">
              <span v-for="(kw, i) in editFormKeywords" :key="i"
                class="inline-flex items-center gap-1 px-2 py-0.5 rounded text-sm"
                style="background-color: var(--accent-light); color: var(--accent-text)">
                {{ kw }}
                <button @click="editFormKeywords.splice(i, 1)" class="hover:opacity-70 leading-none">&times;</button>
              </span>
            </div>
            <div class="flex gap-2">
              <input
                :value="editKeywordInput"
                @input="editKeywordInput = ($event.target as HTMLInputElement).value"
                @keydown.enter.prevent="addEditKeyword"
                placeholder="输入关键字"
                class="flex-1 px-3 py-1.5 rounded border text-sm"
                style="background-color: var(--bg-tertiary); border-color: var(--border); color: var(--text-primary)" />
              <button @click="addEditKeyword"
                class="px-3 py-1.5 text-sm rounded text-white"
                style="background-color: var(--accent)">
                添加
              </button>
            </div>
          </div>

          <div class="flex gap-2 justify-end">
            <button @click="editingId = null"
              class="px-4 py-1.5 text-sm rounded border"
              style="color: var(--text-secondary); border-color: var(--border)">
              取消
            </button>
            <button @click="doEdit"
              class="px-4 py-1.5 text-sm text-white rounded"
              :style="{ backgroundColor: canEditSave ? 'var(--green)' : 'var(--text-muted)' }"
              :disabled="!canEditSave">
              保存
            </button>
          </div>
        </div>

        <!-- Rule display -->
        <div v-else class="flex items-center gap-3 p-3">
          <button @click="toggleEnabled(rule)"
            class="w-9 h-5 rounded-full relative flex-shrink-0"
            :style="{ backgroundColor: rule.enabled ? 'var(--accent)' : 'var(--bg-tertiary)' }">
            <span class="absolute top-0.5 w-4 h-4 rounded-full bg-white transition-all shadow"
              :style="{ left: rule.enabled ? '18px' : '2px' }"></span>
          </button>

          <div class="flex-1 min-w-0 cursor-pointer" @click="startEdit(rule)">
            <div class="font-medium text-sm" style="color: var(--text-primary)">{{ rule.name }}</div>
            <div class="flex flex-wrap gap-1 mt-1">
              <span v-for="(kw, i) in rule.keywords" :key="i"
                class="px-1.5 py-0.5 text-xs rounded"
                style="background-color: var(--accent-light); color: var(--accent-text)">
                {{ kw }}
              </span>
            </div>
          </div>

          <button v-if="rule.id" @click="doDelete(rule.id)"
            class="p-1 rounded flex-shrink-0"
            style="color: var(--red)">
            <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M3 6h18M19 6v14a2 2 0 01-2 2H7a2 2 0 01-2-2V6m3 0V4a2 2 0 012-2h4a2 2 0 012 2v2"/>
            </svg>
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
import { invoke } from '@tauri-apps/api/core'
import { onMounted, ref, computed } from 'vue'

const ruleStore = useRuleStore()
const { rules } = storeToRefs(ruleStore)

// Add form state
const showAddForm = ref(false)
const addFormName = ref('')
const addFormKeywords = ref<string[]>([])
const addKeywordInput = ref('')

// Edit form state
const editingId = ref<number | null>(null)
const editFormName = ref('')
const editFormKeywords = ref<string[]>([])
const editKeywordInput = ref('')

const canAddSave = computed(() => addFormName.value.trim() !== '' && addFormKeywords.value.length > 0)
const canEditSave = computed(() => editFormName.value.trim() !== '' && editFormKeywords.value.length > 0)

function addAddKeyword() {
  const kw = addKeywordInput.value.trim()
  if (kw && !addFormKeywords.value.includes(kw)) {
    addFormKeywords.value.push(kw)
  }
  addKeywordInput.value = ''
}

function addEditKeyword() {
  const kw = editKeywordInput.value.trim()
  if (kw && !editFormKeywords.value.includes(kw)) {
    editFormKeywords.value.push(kw)
  }
  editKeywordInput.value = ''
}

function cancelAdd() {
  showAddForm.value = false
  addFormName.value = ''
  addFormKeywords.value = []
  addKeywordInput.value = ''
}

async function doAdd() {
  if (!canAddSave.value) return
  const rule: Rule = {
    name: addFormName.value,
    keywords: [...addFormKeywords.value],
    enabled: true,
  }
  try {
    await invoke('save_rule', { rule })
    const loaded: Rule[] = await invoke('get_rules')
    rules.value = loaded
    cancelAdd()
  } catch (err) {
    console.error('Failed to add rule:', err)
  }
}

function startEdit(rule: Rule) {
  editingId.value = rule.id || null
  editFormName.value = rule.name
  editFormKeywords.value = [...rule.keywords]
  editKeywordInput.value = ''
}

async function doEdit() {
  if (!canEditSave.value || !editingId.value) return
  const rule: Rule = {
    id: editingId.value,
    name: editFormName.value,
    keywords: [...editFormKeywords.value],
    enabled: true,
  }
  try {
    await invoke('save_rule', { rule })
    const loaded: Rule[] = await invoke('get_rules')
    rules.value = loaded
    editingId.value = null
  } catch (err) {
    console.error('Failed to edit rule:', err)
  }
}

async function toggleEnabled(rule: Rule) {
  rule.enabled = !rule.enabled
  try {
    await invoke('save_rule', { rule })
  } catch (err) {
    rule.enabled = !rule.enabled
    console.error('Failed to toggle rule:', err)
  }
}

async function doDelete(id: number) {
  try {
    await invoke('delete_rule', { id })
    rules.value = rules.value.filter(r => r.id !== id)
    if (editingId.value === id) editingId.value = null
  } catch (err) {
    console.error('Failed to delete rule:', err)
  }
}

onMounted(async () => {
  try {
    const loadedRules: Rule[] = await invoke('get_rules')
    rules.value = loadedRules
  } catch (err) {
    console.error('Failed to load rules:', err)
  }
})
</script>
