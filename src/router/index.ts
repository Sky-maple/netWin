import { createRouter, createWebHashHistory } from 'vue-router'

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: '/',
      name: 'dashboard',
      component: () => import('@/views/DashboardView.vue'),
      meta: { title: '首页仪表盘' },
    },
    {
      path: '/network-info',
      name: 'network-info',
      component: () => import('@/views/NetworkInfoView.vue'),
      meta: { title: '网络信息中心' },
    },
    {
      path: '/diagnostics',
      name: 'diagnostics',
      component: () => import('@/views/DiagnosticsView.vue'),
      meta: { title: '网络诊断中心' },
    },
    {
      path: '/monitor',
      name: 'monitor',
      component: () => import('@/views/MonitorView.vue'),
      meta: { title: '网络连接监控' },
    },
    {
      path: '/learning',
      name: 'learning',
      component: () => import('@/views/LearningView.vue'),
      meta: { title: '网络学习中心' },
    },
    {
      path: '/subnet-lab',
      name: 'subnet-lab',
      component: () => import('@/views/SubnetLabView.vue'),
      meta: { title: '交互式实验室' },
    },
    {
      path: '/commands',
      name: 'commands',
      component: () => import('@/views/CommandsView.vue'),
      meta: { title: '命令学习中心' },
    },
    {
      path: '/troubleshoot',
      name: 'troubleshoot',
      component: () => import('@/views/TroubleshootView.vue'),
      meta: { title: '故障排查中心' },
    },
  ],
})

export default router
