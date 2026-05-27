<template>
  <div v-if="visible" class="fixed inset-0 z-[100] flex items-center justify-center">
    <!-- Backdrop -->
    <div class="absolute inset-0" style="background-color: rgba(0,0,0,0.5)" @click="close"></div>

    <!-- Modal -->
    <div class="relative rounded-xl shadow-xl w-full max-w-md mx-4 p-5"
      style="background-color: var(--bg-secondary); border: 1px solid var(--border)">
      <h3 class="text-lg font-semibold mb-4" style="color: var(--text-primary)">
        {{ rule?.id ? '编辑规则' : '添加规则' }}
      </h3>

      <!-- Rule name -->
      <div class="mb-3">
        <label class="block text-sm font-medium mb-1" style="color: var(--text-secondary)">
          规则名称
        </label>
        <input
          ref="nameInputRef"
          :value="formName"
          @input="onNameInput"
          placeholder="如：验证码、快递通知"
          class="w-full px-3 py-1.5 rounded border text-sm"
          style="background-color: var(--bg-tertiary); border-color: var(--border); color: var(--text-primary)"
          tabindex="0"
          autofocus />
      </div>

      <!-- Keywords -->
      <div class="mb-4">
        <label class="block text-sm font-medium mb-1" style="color: var(--text-secondary)">
          关键字
        </label>
        <div class="flex flex-wrap gap-1.5 mb-2 min-h-[32px]">
          <span v-for="(kw, i) in formKeywords" :key="i"
            class="inline-flex items-center gap-1 px-2 py-0.5 rounded text-sm"
            style="background-color: var(--accent-light); color: var(--accent-text)">
            {{ kw }}
            <button @click="removeKeyword(i)" class="hover:opacity-70 leading-none">&times;</button>
          </span>
        </div>
        <div class="flex gap-2">
          <input
            ref="keywordInputRef"
            :value="keywordInput"
            @input="onKeywordInput"
            @keydown.enter.prevent="addKeyword"
            placeholder="输入关键字后点击添加"
            class="flex-1 px-3 py-1.5 rounded border text-sm"
            style="background-color: var(--bg-tertiary); border-color: var(--border); color: var(--text-primary)"
            tabindex="0" />
          <button @click="addKeyword"
            class="px-3 py-1.5 text-sm rounded text-white"
            style="background-color: var(--accent)">
            添加
          </button>
        </div>
      </div>

      <!-- Actions -->
      <div class="flex gap-2 justify-end">
        <button @click="close"
          class="px-4 py-1.5 text-sm rounded border"
          style="color: var(--text-secondary); border-color: var(--border)"
          tabindex="0">
          取消
        </button>
        <button @click="save"
          class="px-4 py-1.5 text-sm text-white rounded"
          :style="{ backgroundColor: canSave ? 'var(--green)' : 'var(--text-muted)' }"
          :disabled="!canSave"
          tabindex="0">
          保存
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { Rule } from '../types'
import { ref, watch, computed, nextTick } from 'vue'

const props = defineProps<{
  visible: boolean
  rule: Rule | null
}>()

const emit = defineEmits<{
  close: []
  save: [rule: Rule]
}>()

const formName = ref('')
const formEnabled = ref(true)
const formKeywords = ref<string[]>([])
const formId = ref<number | undefined>()
const keywordInput = ref('')

const nameInputRef = ref<HTMLInputElement>()
const keywordInputRef = ref<HTMLInputElement>()

const canSave = computed(() => formName.value.trim() !== '' && formKeywords.value.length > 0)

watch(() => props.visible, async (v) => {
  if (v) {
    if (props.rule) {
      formId.value = props.rule.id
      formName.value = props.rule.name
      formKeywords.value = [...props.rule.keywords]
      formEnabled.value = props.rule.enabled
    } else {
      formId.value = undefined
      formName.value = ''
      formKeywords.value = []
      formEnabled.value = true
    }
    keywordInput.value = ''
    await nextTick()
    nameInputRef.value?.focus()
  }
})

function onNameInput(e: Event) {
  formName.value = (e.target as HTMLInputElement).value
}

function onKeywordInput(e: Event) {
  keywordInput.value = (e.target as HTMLInputElement).value
}

function addKeyword() {
  const kw = keywordInput.value.trim()
  if (kw && !formKeywords.value.includes(kw)) {
    formKeywords.value.push(kw)
  }
  keywordInput.value = ''
  nextTick(() => keywordInputRef.value?.focus())
}

function removeKeyword(index: number) {
  formKeywords.value.splice(index, 1)
}

function close() {
  emit('close')
}

function save() {
  if (!canSave.value) return
  emit('save', {
    id: formId.value,
    name: formName.value,
    keywords: [...formKeywords.value],
    enabled: formEnabled.value,
  })
}
</script>
