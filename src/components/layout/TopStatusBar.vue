<script setup lang="ts">
import { useRoute } from 'vue-router'
import { Refresh, Sunny, Moon, Lock, Unlock } from '@element-plus/icons-vue'
import { useAppStore } from '@/stores/app'

const route = useRoute()
const appStore = useAppStore()
</script>

<template>
  <header class="topbar">
    <div class="topbar-left">
      <span class="route-title">{{ (route.meta.title as string) || 'NetLab Desktop' }}</span>
      <el-tag
        v-if="appStore.overview"
        :type="appStore.overview.is_connected ? 'success' : 'danger'"
        size="small"
        effect="dark"
      >
        {{ appStore.overview.is_connected ? '网络已连接' : '未检测到活动网络' }}
      </el-tag>
      <span v-if="appStore.overview?.primary_ipv4" class="ip-pill mono">
        IPv4: {{ appStore.overview.primary_ipv4 }}
      </span>
      <span v-if="appStore.overview?.primary_gateway" class="ip-pill mono">
        GW: {{ appStore.overview.primary_gateway }}
      </span>
    </div>

    <div class="topbar-right">
      <el-tooltip
        :content="appStore.privilege?.user_note || '权限状态检测中'"
        placement="bottom"
      >
        <div class="priv-badge" :class="{ elevated: appStore.privilege?.is_elevated }">
          <el-icon><component :is="appStore.privilege?.is_elevated ? Unlock : Lock" /></el-icon>
          <span>{{ appStore.privilege?.is_elevated ? '管理员权限' : '标准权限 (安全)' }}</span>
        </div>
      </el-tooltip>

      <el-button
        size="small"
        :icon="Refresh"
        circle
        title="刷新本机网络状态"
        @click="appStore.refreshSystemStatus()"
      />

      <el-button
        size="small"
        :icon="appStore.theme === 'dark' ? Sunny : Moon"
        circle
        :title="appStore.theme === 'dark' ? '切换浅色主题' : '切换深色主题'"
        @click="appStore.toggleTheme()"
      />
    </div>
  </header>
</template>

<style scoped>
.topbar {
  height: 52px;
  flex-shrink: 0;
  padding: 0 20px;
  background: var(--nl-bg-surface);
  border-bottom: 1px solid var(--nl-border);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.topbar-left {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}

.route-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--nl-text-primary);
}

.ip-pill {
  font-size: 12px;
  padding: 2px 8px;
  border-radius: 6px;
  background: var(--nl-bg-elevated);
  border: 1px solid var(--nl-border);
  color: var(--nl-text-secondary);
}

.topbar-right {
  display: flex;
  align-items: center;
  gap: 10px;
}

.priv-badge {
  display: flex;
  align-items: center;
  gap: 5px;
  font-size: 12px;
  padding: 4px 10px;
  border-radius: 999px;
  background: rgba(34, 197, 94, 0.12);
  color: var(--nl-success);
  border: 1px solid rgba(34, 197, 94, 0.25);
}

.priv-badge.elevated {
  background: rgba(245, 158, 11, 0.14);
  color: var(--nl-warning);
  border-color: rgba(245, 158, 11, 0.35);
}
</style>
