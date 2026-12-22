<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  Odometer,
  Connection,
  Cpu,
  Monitor,
  Reading,
  Grid,
  Tickets,
  Tools,
  Fold,
  Expand,
} from '@element-plus/icons-vue'
import { useAppStore } from '@/stores/app'

const route = useRoute()
const router = useRouter()
const appStore = useAppStore()

const navGroups = [
  {
    label: '系统与实战',
    items: [
      { path: '/', title: '首页仪表盘', icon: Odometer },
      { path: '/network-info', title: '网络信息中心', icon: Connection },
      { path: '/diagnostics', title: '网络诊断中心', icon: Cpu },
      { path: '/monitor', title: '网络连接监控', icon: Monitor },
    ],
  },
  {
    label: '学习与实验',
    items: [
      { path: '/learning', title: '网络学习中心', icon: Reading },
      { path: '/subnet-lab', title: '交互式实验室', icon: Grid },
      { path: '/commands', title: '命令学习中心', icon: Tickets },
      { path: '/troubleshoot', title: '故障排查中心', icon: Tools },
    ],
  },
]

const collapsed = computed(() => appStore.sidebarCollapsed)
</script>

<template>
  <aside class="sidebar" :class="{ collapsed }">
    <div class="brand" @click="router.push('/')">
      <div class="brand-logo">NL</div>
      <div v-if="!collapsed" class="brand-text">
        <div class="brand-title">NetLab Desktop</div>
        <div class="brand-sub">Windows 网络工作站</div>
      </div>
    </div>

    <nav class="nav-scroll">
      <div v-for="group in navGroups" :key="group.label" class="nav-group">
        <div v-if="!collapsed" class="nav-group-label">{{ group.label }}</div>
        <button
          v-for="item in group.items"
          :key="item.path"
          class="nav-item"
          :class="{ active: route.path === item.path }"
          :title="collapsed ? item.title : undefined"
          @click="router.push(item.path)"
        >
          <el-icon class="nav-icon"><component :is="item.icon" /></el-icon>
          <span v-if="!collapsed" class="nav-label">{{ item.title }}</span>
        </button>
      </div>
    </nav>

    <div class="sidebar-footer">
      <button class="collapse-btn" @click="appStore.sidebarCollapsed = !collapsed">
        <el-icon><component :is="collapsed ? Expand : Fold" /></el-icon>
        <span v-if="!collapsed">收起导航</span>
      </button>
    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  width: 224px;
  flex-shrink: 0;
  background: var(--nl-bg-sidebar);
  border-right: 1px solid #1e293b;
  display: flex;
  flex-direction: column;
  color: #e2e8f0;
  transition: width 0.2s ease;
  user-select: none;
}

.sidebar.collapsed {
  width: 68px;
}

.brand {
  height: 58px;
  padding: 0 14px;
  display: flex;
  align-items: center;
  gap: 11px;
  border-bottom: 1px solid #1e293b;
  cursor: pointer;
}

.brand-logo {
  width: 34px;
  height: 34px;
  border-radius: 9px;
  background: linear-gradient(135deg, #0284c7, #38bdf8);
  color: #0b1120;
  font-weight: 800;
  font-size: 14px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.brand-title {
  font-size: 14px;
  font-weight: 700;
  color: #f8fafc;
  line-height: 1.2;
}

.brand-sub {
  font-size: 11px;
  color: #94a3b8;
}

.nav-scroll {
  flex: 1;
  overflow-y: auto;
  padding: 12px 10px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.nav-group-label {
  font-size: 11px;
  font-weight: 600;
  color: #64748b;
  padding: 0 10px 6px;
  letter-spacing: 0.04em;
}

.nav-item {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 9px 11px;
  margin-bottom: 3px;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: #cbd5e1;
  font-size: 13.5px;
  cursor: pointer;
  text-align: left;
  transition: background-color 0.15s, color 0.15s;
}

.sidebar.collapsed .nav-item {
  justify-content: center;
  padding: 10px;
}

.nav-item:hover {
  background: rgba(56, 189, 248, 0.1);
  color: #f8fafc;
}

.nav-item.active {
  background: rgba(56, 189, 248, 0.18);
  color: #38bdf8;
  font-weight: 600;
}

.nav-icon {
  font-size: 17px;
  flex-shrink: 0;
}

.sidebar-footer {
  padding: 10px;
  border-top: 1px solid #1e293b;
}

.collapse-btn {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding: 8px;
  border-radius: 8px;
  border: 1px solid #1e293b;
  background: rgba(255, 255, 255, 0.03);
  color: #94a3b8;
  font-size: 12.5px;
  cursor: pointer;
}

.collapse-btn:hover {
  color: #f1f5f9;
  border-color: #334155;
}
</style>
