<script setup lang="ts">
import { onMounted } from 'vue'
import SidebarNav from '@/components/layout/SidebarNav.vue'
import TopStatusBar from '@/components/layout/TopStatusBar.vue'
import { useAppStore } from '@/stores/app'

const appStore = useAppStore()

onMounted(() => {
  appStore.initApp()
})
</script>

<template>
  <div class="app-shell">
    <SidebarNav />
    <div class="app-workspace">
      <TopStatusBar />
      <main class="app-content">
        <router-view />
      </main>
    </div>
  </div>
</template>

<style scoped>
.app-shell {
  display: flex;
  width: 100vw;
  height: 100vh;
  background: var(--nl-bg-canvas);
  color: var(--nl-text-primary);
}

.app-workspace {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}

.app-content {
  flex: 1;
  min-height: 0;
  overflow: hidden;
}
</style>
