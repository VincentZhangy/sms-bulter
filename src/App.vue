<template>
  <Layout />
</template>

<script setup lang="ts">
import Layout from './components/Layout.vue'
import { useSmsListener } from './composables/useSmsListener'
import { onMounted } from 'vue'

const { startListening } = useSmsListener()

onMounted(async () => {
  await startListening()
})
</script>
