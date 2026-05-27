import { defineStore } from 'pinia'
import { ref, watch, computed } from 'vue'

export type Theme = 'light' | 'dark' | 'blue' | 'green' | 'purple'
export type Locale = 'zh-CN' | 'en'

const STORAGE_KEY = 'sms-butler-settings'

interface StoredSettings {
  locale: Locale
  theme: Theme
}

function loadSettings(): StoredSettings {
  try {
    const stored = localStorage.getItem(STORAGE_KEY)
    if (stored) return JSON.parse(stored)
  } catch {}
  return { locale: 'zh-CN', theme: 'light' }
}

function saveSettings(locale: Locale, theme: Theme) {
  localStorage.setItem(STORAGE_KEY, JSON.stringify({ locale, theme }))
}

export const useSettingsStore = defineStore('settings', () => {
  const settings = ref(loadSettings())

  function setLocale(locale: Locale) {
    settings.value.locale = locale
  }

  function setTheme(theme: Theme) {
    settings.value.theme = theme
    document.documentElement.setAttribute('data-theme', theme)
  }

  // Persist on change
  watch(
    settings,
    (s) => saveSettings(s.locale, s.theme),
    { deep: true },
  )

  // Apply theme on init
  document.documentElement.setAttribute('data-theme', settings.value.theme)

  return {
    locale: computed(() => settings.value.locale),
    theme: computed(() => settings.value.theme),
    setLocale,
    setTheme,
  }
})
