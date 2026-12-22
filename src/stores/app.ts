import { defineStore } from 'pinia'
import { ref } from 'vue'
import { networkApi } from '@/api/network'
import { learningApi } from '@/api/learning'
import { isTauriRuntime } from '@/api/tauri'
import type { NetworkOverview, PrivilegeStatus } from '@/types/network'

export const useAppStore = defineStore('app', () => {
  const theme = ref<'dark' | 'light'>('dark')
  const sidebarCollapsed = ref(false)
  const overview = ref<NetworkOverview | null>(null)
  const privilege = ref<PrivilegeStatus | null>(null)
  const runtimeError = ref<string | null>(null)
  const tauriAvailable = ref(isTauriRuntime())

  function applyTheme(mode: 'dark' | 'light') {
    theme.value = mode
    const root = document.documentElement
    root.classList.remove('dark', 'light')
    root.classList.add(mode)
  }

  async function toggleTheme() {
    const next = theme.value === 'dark' ? 'light' : 'dark'
    applyTheme(next)
    if (tauriAvailable.value) {
      try {
        await learningApi.setPreference('theme', next)
      } catch {
        // 忽略偏好存储失败
      }
    }
  }

  async function initApp() {
    applyTheme('dark')
    if (!tauriAvailable.value) {
      runtimeError.value = '当前运行在浏览器预览模式，需通过 Tauri Windows 桌面端运行以读取本机真实网络状态。'
      return
    }
    try {
      const savedTheme = await learningApi.getPreference('theme')
      if (savedTheme === 'light' || savedTheme === 'dark') {
        applyTheme(savedTheme)
      }
    } catch {
      // 使用默认深色主题
    }

    await refreshSystemStatus()
  }

  async function refreshSystemStatus() {
    if (!tauriAvailable.value) return
    try {
      const [priv, ov] = await Promise.all([
        networkApi.getPrivilegeStatus(),
        networkApi.getOverview(),
      ])
      privilege.value = priv
      overview.value = ov
      runtimeError.value = null
    } catch (err) {
      runtimeError.value = err instanceof Error ? err.message : String(err)
    }
  }

  return {
    theme,
    sidebarCollapsed,
    overview,
    privilege,
    runtimeError,
    tauriAvailable,
    applyTheme,
    toggleTheme,
    initApp,
    refreshSystemStatus,
  }
})
