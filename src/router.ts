import { createRouter, createWebHistory } from 'vue-router'

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: '/',
      component: () => import('./views/MessagesView.vue'),
    },
    {
      path: '/messages/:type',
      name: 'messages-by-type',
      component: () => import('./views/MessageListView.vue'),
    },
    {
      path: '/rules',
      component: () => import('./views/RulesView.vue'),
    },
    {
      path: '/settings',
      component: () => import('./views/SettingsView.vue'),
    },
  ],
})

export default router
