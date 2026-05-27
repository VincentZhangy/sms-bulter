<template>
  <div class="min-h-screen" :style="{ backgroundColor: 'var(--bg-primary)', color: 'var(--text-primary)' }">
    <nav class="border-b px-4 py-3 flex items-center justify-between gap-4"
      :style="{ backgroundColor: 'var(--bg-secondary)', borderColor: 'var(--border)' }">
      <h1 class="text-lg font-semibold" :style="{ color: 'var(--text-primary)' }">{{ $t('app.title') }}</h1>
      <div class="flex items-center gap-2">
        <router-link v-for="tab in tabs" :key="tab.path" :to="tab.path"
          class="px-3 py-1.5 rounded-md text-sm font-medium transition-colors"
          :class="route.path === tab.path
            ? ''
            : ''"
          :style="route.path === tab.path
            ? { backgroundColor: 'var(--accent-light)', color: 'var(--accent-text)' }
            : { color: 'var(--text-secondary)' }">
          {{ $t(tab.labelKey) }}
        </router-link>

        <div class="relative" ref="themeRef">
          <button @click="showTheme = !showTheme"
            class="p-1.5 rounded-md transition-colors"
            :style="{ color: 'var(--text-secondary)' }">
            <svg xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <circle cx="12" cy="12" r="5"/><path d="M12 1v2M12 21v2M4.22 4.22l1.42 1.42M18.36 18.36l1.42 1.42M1 12h2M21 12h2M4.22 19.78l1.42-1.42M18.36 5.64l1.42-1.42"/>
            </svg>
          </button>
          <div v-if="showTheme"
            class="absolute right-0 top-full mt-1 rounded-lg shadow-lg border z-50 min-w-[140px] py-1"
            :style="{ backgroundColor: 'var(--bg-secondary)', borderColor: 'var(--border)' }">
            <button v-for="t in themes" :key="t.value" @click="selectTheme(t.value)"
              class="w-full text-left px-3 py-1.5 text-sm transition-colors"
              :style="settings.theme === t.value
                ? { backgroundColor: 'var(--accent-light)', color: 'var(--accent-text)' }
                : { color: 'var(--text-primary)' }">
              {{ t.label }}
            </button>
          </div>
        </div>

        <div class="relative" ref="langRef">
          <button @click="showLang = !showLang"
            class="p-1.5 rounded-md transition-colors text-sm font-medium"
            :style="{ color: 'var(--text-secondary)' }">
            {{ settings.locale === 'zh-CN' ? '中文' : 'EN' }}
          </button>
          <div v-if="showLang"
            class="absolute right-0 top-full mt-1 rounded-lg shadow-lg border z-50 min-w-[100px] py-1"
            :style="{ backgroundColor: 'var(--bg-secondary)', borderColor: 'var(--border)' }">
            <button @click="selectLocale('zh-CN')"
              class="w-full text-left px-3 py-1.5 text-sm transition-colors"
              :style="settings.locale === 'zh-CN'
                ? { backgroundColor: 'var(--accent-light)', color: 'var(--accent-text)' }
                : { color: 'var(--text-primary)' }">
              中文
            </button>
            <button @click="selectLocale('en')"
              class="w-full text-left px-3 py-1.5 text-sm transition-colors"
              :style="settings.locale === 'en'
                ? { backgroundColor: 'var(--accent-light)', color: 'var(--accent-text)' }
                : { color: 'var(--text-primary)' }">
              English
            </button>
          </div>
        </div>
      </div>
    </nav>
    <main class="p-4">
      <router-view />
    </main>
  </div>
</template>

<script setup lang="ts">
import { useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { useSettingsStore } from '../stores/settings'
import { ref, computed, onMounted, onUnmounted } from 'vue'

const route = useRoute()
const { locale, t } = useI18n()
const settings = useSettingsStore()

const tabs = [
  { path: '/', labelKey: 'nav.messages' },
  { path: '/rules', labelKey: 'nav.rules' },
  { path: '/settings', labelKey: 'nav.settings' },
]

const themeValues = ['light', 'dark', 'blue', 'green', 'purple'] as const
const themes = computed(() =>
  themeValues.map((v) => ({
    value: v,
    label: t(`settings.themes.${v}`),
  }))
)

const showTheme = ref(false)
const showLang = ref(false)
const themeRef = ref<HTMLElement>()
const langRef = ref<HTMLElement>()

function selectTheme(theme: string) {
  settings.setTheme(theme as any)
  showTheme.value = false
}

function selectLocale(loc: string) {
  settings.setLocale(loc as any)
  locale.value = loc
  showLang.value = false
}

function handleClickOutside(e: MouseEvent) {
  if (themeRef.value && !themeRef.value.contains(e.target as Node)) {
    showTheme.value = false
  }
  if (langRef.value && !langRef.value.contains(e.target as Node)) {
    showLang.value = false
  }
}

onMounted(() => document.addEventListener('click', handleClickOutside))
onUnmounted(() => document.removeEventListener('click', handleClickOutside))
</script>
