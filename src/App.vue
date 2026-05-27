<template>
  <Layout />
</template>

<script setup lang="ts">
import Layout from './components/Layout.vue'
import { useMessageListener } from './composables/useMessageListener'
import { onMounted } from 'vue'

const { startListening } = useMessageListener()

onMounted(async () => {
  await startListening()
})
</script>
