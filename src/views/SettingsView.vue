<template>
  <div class="space-y-4">
    <h2 class="text-xl font-semibold" :style="{ color: 'var(--text-primary)' }">{{ $t('settings.title') }}</h2>

    <!-- Language -->
    <div class="rounded-lg p-4 border"
      :style="{ backgroundColor: 'var(--bg-secondary)', borderColor: 'var(--border)' }">
      <h3 class="font-medium mb-2" :style="{ color: 'var(--text-primary)' }">{{ $t('settings.language') }}</h3>
      <select v-model="selectedLocale" @change="changeLocale"
        class="px-3 py-1.5 rounded border text-sm w-full max-w-xs"
        :style="{ backgroundColor: 'var(--bg-tertiary)', borderColor: 'var(--border)', color: 'var(--text-primary)' }">
        <option value="zh-CN">中文</option>
        <option value="en">English</option>
      </select>
    </div>

    <!-- Theme -->
    <div class="rounded-lg p-4 border"
      :style="{ backgroundColor: 'var(--bg-secondary)', borderColor: 'var(--border)' }">
      <h3 class="font-medium mb-2" :style="{ color: 'var(--text-primary)' }">{{ $t('settings.theme') }}</h3>
      <select v-model="selectedTheme" @change="changeTheme"
        class="px-3 py-1.5 rounded border text-sm w-full max-w-xs"
        :style="{ backgroundColor: 'var(--bg-tertiary)', borderColor: 'var(--border)', color: 'var(--text-primary)' }">
        <option value="light">{{ $t('settings.themes.light') }}</option>
        <option value="dark">{{ $t('settings.themes.dark') }}</option>
        <option value="blue">{{ $t('settings.themes.blue') }}</option>
        <option value="green">{{ $t('settings.themes.green') }}</option>
        <option value="purple">{{ $t('settings.themes.purple') }}</option>
      </select>
    </div>

    <!-- Test Notification (Desktop) -->
    <div class="rounded-lg p-4 border"
      :style="{ backgroundColor: 'var(--bg-secondary)', borderColor: 'var(--border)' }">
      <h3 class="font-medium mb-2" :style="{ color: 'var(--text-primary)' }">{{ $t('settings.testNotification.title') }}</h3>
      <p class="text-sm mb-3" :style="{ color: 'var(--text-secondary)' }">
        {{ $t('settings.testNotification.description') }}
      </p>
      <div class="flex gap-2 mb-2">
        <input v-model="testSender" :placeholder="$t('settings.testNotification.sender')"
          class="flex-1 px-3 py-1.5 rounded border text-sm"
          :style="{ backgroundColor: 'var(--bg-tertiary)', borderColor: 'var(--border)', color: 'var(--text-primary)' }" />
        <input v-model="testBody" :placeholder="$t('settings.testNotification.body')"
          class="flex-1 px-3 py-1.5 rounded border text-sm"
          :style="{ backgroundColor: 'var(--bg-tertiary)', borderColor: 'var(--border)', color: 'var(--text-primary)' }" />
      </div>
      <div class="flex gap-2 flex-wrap">
        <button @click="sendTest('10690001', '【快递】您的取件码是 885623，请到菜鸟驿站取件')"
          class="px-2 py-1 text-xs rounded transition-colors border"
          :style="{ color: 'var(--accent)', borderColor: 'var(--border)' }">
          📦 快递取件
        </button>
        <button @click="sendTest('10690002', '【阿里云】您的验证码是 372851，5分钟内有效')"
          class="px-2 py-1 text-xs rounded transition-colors border"
          :style="{ color: 'var(--accent)', borderColor: 'var(--border)' }">
          🔐 验证码
        </button>
        <button @click="sendTest('支付宝', '您有一笔收款，金额 +128.00元')"
          class="px-2 py-1 text-xs rounded transition-colors border"
          :style="{ color: 'var(--accent)', borderColor: 'var(--border)' }">
          💳 支付宝
        </button>
        <button @click="sendTest('微信支付', '微信支付收款 56.00元')"
          class="px-2 py-1 text-xs rounded transition-colors border"
          :style="{ color: 'var(--accent)', borderColor: 'var(--border)' }">
          💰 微信支付
        </button>
        <button @click="sendTest('中国银行', '您尾号8888的账户消费 200.00元，余额 5000.00元')"
          class="px-2 py-1 text-xs rounded transition-colors border"
          :style="{ color: 'var(--accent)', borderColor: 'var(--border)' }">
          🏦 银行通知
        </button>
        <button @click="sendTest('顺丰速运', '您的快递已到达，请及时取件')"
          class="px-2 py-1 text-xs rounded transition-colors border"
          :style="{ color: 'var(--accent)', borderColor: 'var(--border)' }">
          🚚 物流
        </button>
      </div>
      <div class="flex gap-2 mt-2">
        <button @click="sendCustomTest"
          class="px-3 py-1.5 text-white text-sm rounded-md transition-colors"
          :style="{ backgroundColor: 'var(--accent)' }"
          :disabled="!testSender || !testBody">
          {{ $t('settings.testNotification.send') }}
        </button>
      </div>
    </div>

    <!-- Notification Listener -->
    <div class="rounded-lg p-4 border"
      :style="{ backgroundColor: 'var(--bg-secondary)', borderColor: 'var(--border)' }">
      <h3 class="font-medium mb-2" :style="{ color: 'var(--text-primary)' }">{{ $t('settings.notification.title') }}</h3>
      <p class="text-sm mb-3" :style="{ color: 'var(--text-secondary)' }">
        {{ $t('settings.notification.description') }}
      </p>
      <button @click="requestNotificationPermission"
        class="px-3 py-1.5 text-white text-sm rounded-md transition-colors"
        :style="{ backgroundColor: 'var(--accent)' }">
        {{ $t('settings.notification.button') }}
      </button>
    </div>

    <!-- Privacy -->
    <div class="rounded-lg p-4 border"
      :style="{ backgroundColor: 'var(--bg-secondary)', borderColor: 'var(--border)' }">
      <h3 class="font-medium mb-2" :style="{ color: 'var(--text-primary)' }">{{ $t('settings.privacy.title') }}</h3>
      <p class="text-sm" :style="{ color: 'var(--text-secondary)' }">
        {{ $t('settings.privacy.description') }}
      </p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { useI18n } from 'vue-i18n'
import { useSettingsStore } from '../stores/settings'
import { ref, onMounted } from 'vue'

const { locale } = useI18n()
const settings = useSettingsStore()

const selectedLocale = ref(settings.locale)
const selectedTheme = ref(settings.theme)
const testSender = ref('')
const testBody = ref('')

function changeLocale() {
  settings.setLocale(selectedLocale.value as any)
  locale.value = selectedLocale.value
}

function changeTheme() {
  settings.setTheme(selectedTheme.value as any)
}

async function sendTest(sender: string, body: string) {
  try {
    const result = await invoke('test_notification', { sender, body })
    console.log('Test notification processed:', result)
  } catch (err) {
    console.error('Failed to send test notification:', err)
  }
}

async function sendCustomTest() {
  if (!testSender.value || !testBody.value) return
  await sendTest(testSender.value, testBody.value)
  testSender.value = ''
  testBody.value = ''
}

async function requestNotificationPermission() {
  try {
    await invoke('open_notification_listener_settings')
  } catch (err) {
    console.error('Failed to open settings:', err)
  }
}

onMounted(() => {
  selectedLocale.value = settings.locale
  selectedTheme.value = settings.theme
})
</script>
