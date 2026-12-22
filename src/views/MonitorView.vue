<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { Refresh, Search } from '@element-plus/icons-vue'
import { networkApi } from '@/api/network'
import { isTauriRuntime } from '@/api/tauri'
import type { ConnectionEntry } from '@/types/network'

const connections = ref<ConnectionEntry[]>([])
const loading = ref(false)
const errorMsg = ref<string | null>(null)
const autoRefresh = ref(true)
const protoFilter = ref<'ALL' | 'TCP' | 'UDP'>('ALL')
const stateFilter = ref<string>('ALL')
const searchText = ref('')
const addedCount = ref(0)
const removedCount = ref(0)

let prevKeys = new Set<string>()
const newlyAddedKeys = ref<Set<string>>(new Set())
let timer: number | null = null

function connKey(c: ConnectionEntry): string {
  return `${c.protocol}|${c.local_address}:${c.local_port}|${c.remote_address}:${c.remote_port}|${c.pid}|${c.state}`
}

const availableStates = computed(() => {
  const set = new Set<string>()
  for (const c of connections.value) set.add(c.state)
  return Array.from(set).sort()
})

const filteredConnections = computed(() => {
  const q = searchText.value.trim().toLowerCase()
  return connections.value.filter((c) => {
    if (protoFilter.value !== 'ALL' && c.protocol !== protoFilter.value) return false
    if (stateFilter.value !== 'ALL' && c.state !== stateFilter.value) return false
    if (!q) return true
    return (
      c.process_name.toLowerCase().includes(q) ||
      String(c.pid).includes(q) ||
      String(c.local_port).includes(q) ||
      String(c.remote_port).includes(q) ||
      c.local_address.includes(q) ||
      c.remote_address.includes(q)
    )
  })
})

const stats = computed(() => ({
  total: connections.value.length,
  listen: connections.value.filter((c) => c.state === 'LISTEN').length,
  established: connections.value.filter((c) => c.state === 'ESTABLISHED').length,
  udp: connections.value.filter((c) => c.protocol === 'UDP').length,
}))

async function refresh() {
  if (!isTauriRuntime()) {
    errorMsg.value = '当前处于浏览器预览模式，需在 Windows Tauri 客户端中运行以实时监控本机 TCP/UDP 套接字与进程 PID。'
    return
  }
  loading.value = true
  errorMsg.value = null
  try {
    const list = await networkApi.getConnections()
    const nextKeys = new Set(list.map(connKey))
    if (prevKeys.size > 0) {
      const added = new Set<string>()
      let rem = 0
      for (const k of nextKeys) {
        if (!prevKeys.has(k)) added.add(k)
      }
      for (const k of prevKeys) {
        if (!nextKeys.has(k)) rem++
      }
      newlyAddedKeys.value = added
      addedCount.value = added.size
      removedCount.value = rem
    }
    prevKeys = nextKeys
    connections.value = list
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

function stateTagType(state: string): 'success' | 'warning' | 'info' | 'danger' | 'primary' {
  if (state === 'ESTABLISHED') return 'success'
  if (state === 'LISTEN') return 'primary'
  if (state === 'TIME_WAIT' || state === 'CLOSE_WAIT') return 'warning'
  return 'info'
}

onMounted(async () => {
  await refresh()
  timer = window.setInterval(() => {
    if (autoRefresh.value) refresh()
  }, 3000)
})

onBeforeUnmount(() => {
  if (timer !== null) window.clearInterval(timer)
})
</script>

<template>
  <div class="nl-page">
    <div class="nl-page-header">
      <div>
        <h1 class="nl-page-title">网络连接监控</h1>
        <p class="nl-page-subtitle">
          通过 Win32 GetExtendedTcpTable / GetExtendedUdpTable 实时映射本机活动端口、远程地址与进程 PID
        </p>
      </div>
      <div class="toolbar">
        <el-switch v-model="autoRefresh" active-text="3s 自动刷新" />
        <el-button type="primary" :icon="Refresh" :loading="loading" @click="refresh">
          立即刷新
        </el-button>
      </div>
    </div>

    <el-alert v-if="errorMsg" type="warning" show-icon :closable="false" :title="errorMsg" />

    <div class="stat-strip">
      <div class="nl-card mini-stat">
        <span>总连接/端点</span>
        <strong class="mono">{{ stats.total }}</strong>
      </div>
      <div class="nl-card mini-stat">
        <span>TCP LISTEN</span>
        <strong class="mono">{{ stats.listen }}</strong>
      </div>
      <div class="nl-card mini-stat">
        <span>TCP ESTABLISHED</span>
        <strong class="mono">{{ stats.established }}</strong>
      </div>
      <div class="nl-card mini-stat">
        <span>UDP 端点</span>
        <strong class="mono">{{ stats.udp }}</strong>
      </div>
      <div class="nl-card mini-stat">
        <span>本次变化</span>
        <strong class="mono">+{{ addedCount }} / -{{ removedCount }}</strong>
      </div>
    </div>

    <div class="nl-card">
      <div class="filter-bar">
        <el-radio-group v-model="protoFilter" size="small">
          <el-radio-button value="ALL">全部协议</el-radio-button>
          <el-radio-button value="TCP">仅 TCP</el-radio-button>
          <el-radio-button value="UDP">仅 UDP</el-radio-button>
        </el-radio-group>

        <el-select v-model="stateFilter" size="small" style="width: 160px">
          <el-option label="全部状态" value="ALL" />
          <el-option v-for="st in availableStates" :key="st" :label="st" :value="st" />
        </el-select>

        <el-input
          v-model="searchText"
          size="small"
          clearable
          placeholder="筛选进程名 / PID / 端口 / IP..."
          :prefix-icon="Search"
          style="width: 260px"
        />
      </div>

      <el-table :data="filteredConnections" stripe max-height="560" style="width: 100%">
        <el-table-column prop="protocol" label="协议" width="75" class-name="mono" />
        <el-table-column prop="process_name" label="进程名称" min-width="160">
          <template #default="{ row }">
            <span>{{ row.process_name }}</span>
            <el-tag
              v-if="newlyAddedKeys.has(connKey(row))"
              size="small"
              type="success"
              style="margin-left: 6px"
            >
              NEW
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="pid" label="PID" width="85" sortable class-name="mono" />
        <el-table-column label="本地地址 : 端口" min-width="180" class-name="mono">
          <template #default="{ row }">
            {{ row.local_address }}:{{ row.local_port }}
          </template>
        </el-table-column>
        <el-table-column label="远程地址 : 端口" min-width="180" class-name="mono">
          <template #default="{ row }">
            {{ row.remote_address }}:{{ row.remote_port }}
          </template>
        </el-table-column>
        <el-table-column prop="state" label="状态" width="140">
          <template #default="{ row }">
            <el-tag size="small" :type="stateTagType(row.state)">{{ row.state }}</el-tag>
          </template>
        </el-table-column>
      </el-table>
    </div>
  </div>
</template>

<style scoped>
.toolbar {
  display: flex;
  align-items: center;
  gap: 12px;
}

.stat-strip {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 12px;
}

.mini-stat {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px 14px;
}

.mini-stat span {
  font-size: 12px;
  color: var(--nl-text-secondary);
}

.mini-stat strong {
  font-size: 19px;
}

.filter-bar {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  align-items: center;
  margin-bottom: 12px;
}

@media (max-width: 1180px) {
  .stat-strip {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
