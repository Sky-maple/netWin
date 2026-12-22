<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Connection, Cpu, Monitor, Reading, Refresh, Right } from '@element-plus/icons-vue'
import TrafficChart, { type TrafficPoint } from '@/components/charts/TrafficChart.vue'
import { networkApi } from '@/api/network'
import { isTauriRuntime } from '@/api/tauri'
import { CURRICULUM_STAGES } from '@/data/curriculum'
import { TROUBLESHOOT_CASES } from '@/data/troubleshooting'
import { useAppStore } from '@/stores/app'
import { useDiagnosticsStore } from '@/stores/diagnostics'
import { useLearningStore } from '@/stores/learning'
import { formatBytesRate, formatBytesTotal, formatLinkSpeed } from '@/utils/format'
import type { NetworkAdapterInfo } from '@/types/network'

const router = useRouter()
const appStore = useAppStore()
const diagStore = useDiagnosticsStore()
const learningStore = useLearningStore()

const adapters = ref<NetworkAdapterInfo[]>([])
const trafficPoints = ref<TrafficPoint[]>([])
const currentRxRate = ref(0)
const currentTxRate = ref(0)
const loadingAdapters = ref(false)
let prevSnapshot: { ts: number; rx: number; tx: number } | null = null
let timer: number | null = null

const totalLessons = computed(() =>
  CURRICULUM_STAGES.reduce((sum, s) => sum + s.lessons.length, 0)
)
const lessonPct = computed(() =>
  totalLessons.value > 0
    ? Math.round((learningStore.stats.completed_lessons / totalLessons.value) * 100)
    : 0
)

const activeAdapters = computed(() =>
  adapters.value.filter((a) => a.status === 'Up' && !a.is_loopback)
)

const pendingCases = computed(() => TROUBLESHOOT_CASES.slice(0, 4))

async function loadDashboardData() {
  if (!isTauriRuntime()) return
  loadingAdapters.value = true
  try {
    const [list] = await Promise.all([
      networkApi.getAdapters(),
      appStore.refreshSystemStatus(),
      diagStore.refreshHistory(),
      learningStore.loadAll(),
    ])
    adapters.value = list
  } finally {
    loadingAdapters.value = false
  }
}

async function pollTraffic() {
  if (!isTauriRuntime()) return
  try {
    const snap = await networkApi.getLiveTraffic()
    if (prevSnapshot && snap.timestamp_ms > prevSnapshot.ts) {
      const dtSec = (snap.timestamp_ms - prevSnapshot.ts) / 1000
      const rxDelta = Math.max(0, snap.total_rx_bytes - prevSnapshot.rx)
      const txDelta = Math.max(0, snap.total_tx_bytes - prevSnapshot.tx)
      const rxRate = rxDelta / dtSec
      const txRate = txDelta / dtSec
      currentRxRate.value = rxRate
      currentTxRate.value = txRate

      const now = new Date()
      const label = [now.getHours(), now.getMinutes(), now.getSeconds()]
        .map((n) => String(n).padStart(2, '0'))
        .join(':')

      trafficPoints.value.push({ time: label, rxRate, txRate })
      if (trafficPoints.value.length > 30) {
        trafficPoints.value.shift()
      }
    }
    prevSnapshot = {
      ts: snap.timestamp_ms,
      rx: snap.total_rx_bytes,
      tx: snap.total_tx_bytes,
    }
  } catch {
    // 忽略单次采样错误
  }
}

function runQuickPingGateway() {
  const gw = appStore.overview?.primary_gateway || '127.0.0.1'
  diagStore.queuePreset({
    tool: 'ping',
    target: gw,
    count: 4,
    timeout_ms: 2000,
    ipv4_only: true,
    ipv6_only: false,
  })
  router.push('/diagnostics')
}

function runQuickPublicPing() {
  diagStore.queuePreset({
    tool: 'ping',
    target: '223.5.5.5',
    count: 4,
    timeout_ms: 2000,
    ipv4_only: true,
    ipv6_only: false,
  })
  router.push('/diagnostics')
}

onMounted(async () => {
  await loadDashboardData()
  await pollTraffic()
  timer = window.setInterval(pollTraffic, 1500)
})

onBeforeUnmount(() => {
  if (timer !== null) window.clearInterval(timer)
})
</script>

<template>
  <div class="nl-page">
    <div class="nl-page-header">
      <div>
        <h1 class="nl-page-title">工作站总览仪表盘</h1>
        <p class="nl-page-subtitle">
          实时监测 Windows 本机网络状态、吞吐流量，并追踪学习与实战进度
        </p>
      </div>
      <div class="quick-actions">
        <el-button type="primary" :icon="Cpu" @click="runQuickPingGateway">
          Ping 默认网关
        </el-button>
        <el-button :icon="Connection" @click="runQuickPublicPing">
          Ping 223.5.5.5
        </el-button>
        <el-button :icon="Refresh" :loading="loadingAdapters" @click="loadDashboardData">
          刷新状态
        </el-button>
      </div>
    </div>

    <el-alert
      v-if="appStore.runtimeError"
      type="warning"
      show-icon
      :closable="false"
      :title="appStore.runtimeError"
    />

    <!-- 顶部 4 项核心指标卡片 -->
    <div class="kpi-grid">
      <div class="nl-card kpi-card">
        <div class="kpi-label">本机网络状态与主 IP</div>
        <div class="kpi-value mono">
          {{ appStore.overview?.primary_ipv4 || (appStore.tauriAvailable ? '未获取 IPv4' : '等待桌面端') }}
        </div>
        <div class="kpi-meta">
          主网卡：{{ appStore.overview?.primary_adapter || '-' }}（活动 {{ appStore.overview?.active_adapter_count ?? 0 }} / {{ appStore.overview?.total_adapter_count ?? 0 }}）
        </div>
      </div>

      <div class="nl-card kpi-card">
        <div class="kpi-label">默认网关与 DNS</div>
        <div class="kpi-value mono">
          {{ appStore.overview?.primary_gateway || '-' }}
        </div>
        <div class="kpi-meta mono">
          DNS: {{ appStore.overview?.dns_servers?.slice(0, 2).join(', ') || '-' }}
        </div>
      </div>

      <div class="nl-card kpi-card">
        <div class="kpi-label">实时吞吐速率 (Win32 GetIfTable2)</div>
        <div class="kpi-value mono">
          ↓ {{ formatBytesRate(currentRxRate) }}
        </div>
        <div class="kpi-meta mono">
          ↑ 上传：{{ formatBytesRate(currentTxRate) }}
        </div>
      </div>

      <div class="nl-card kpi-card">
        <div class="kpi-label">本地学习与实验进度 (SQLite)</div>
        <div class="kpi-value">
          {{ learningStore.stats.completed_lessons }} / {{ totalLessons }} 课时
        </div>
        <div class="kpi-meta">
          已练命令 {{ learningStore.stats.practiced_commands }} · 完成实验 {{ learningStore.stats.completed_labs }} · 诊断 {{ learningStore.stats.total_diagnostics_run }} 次
        </div>
      </div>
    </div>

    <!-- 中段：实时流量图表 + 活动网卡概览 -->
    <div class="main-grid">
      <div class="nl-card">
        <div class="nl-card-header">
          <span class="nl-card-title">
            <el-icon><Monitor /></el-icon>
            实时网卡流量趋势（1.5s 采样）
          </span>
          <el-button text size="small" @click="router.push('/monitor')">
            查看活动连接 <el-icon><Right /></el-icon>
          </el-button>
        </div>
        <TrafficChart :points="trafficPoints" />
      </div>

      <div class="nl-card">
        <div class="nl-card-header">
          <span class="nl-card-title">
            <el-icon><Connection /></el-icon>
            活动网卡摘要
          </span>
          <el-button text size="small" @click="router.push('/network-info')">
            全部网卡与路由 <el-icon><Right /></el-icon>
          </el-button>
        </div>
        <div v-if="activeAdapters.length === 0" class="empty-tip">
          暂无在线物理/虚拟网卡数据
        </div>
        <div v-else class="adapter-list">
          <div v-for="nic in activeAdapters.slice(0, 4)" :key="nic.index" class="adapter-row">
            <div>
              <div class="adapter-name">{{ nic.name }}</div>
              <div class="adapter-desc">{{ nic.description }}</div>
            </div>
            <div class="adapter-stats mono">
              <div>{{ nic.ipv4_addresses[0]?.address || '无 IPv4' }}</div>
              <div class="sub">
                {{ formatLinkSpeed(nic.transmit_link_speed_bps) }} · 收 {{ formatBytesTotal(nic.rx_bytes) }}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 下段：学习进度 + 待完成案例 + 最近诊断记录 -->
    <div class="bottom-grid">
      <div class="nl-card">
        <div class="nl-card-header">
          <span class="nl-card-title">
            <el-icon><Reading /></el-icon>
            课程学习总进度
          </span>
          <el-button text size="small" @click="router.push('/learning')">继续学习</el-button>
        </div>
        <el-progress :percentage="lessonPct" :stroke-width="12" />
        <div class="stage-mini-list">
          <div v-for="st in CURRICULUM_STAGES" :key="st.id" class="stage-mini-item">
            <span>{{ st.stageTitle }}</span>
            <span class="mono">
              {{
                st.lessons.filter((l) => learningStore.progressMap[l.id]?.status === 'completed').length
              }} / {{ st.lessons.length }}
            </span>
          </div>
        </div>
      </div>

      <div class="nl-card">
        <div class="nl-card-header">
          <span class="nl-card-title">实战排障与实验推荐</span>
          <el-button text size="small" @click="router.push('/troubleshoot')">进入排障中心</el-button>
        </div>
        <div class="case-mini-list">
          <div
            v-for="c in pendingCases"
            :key="c.id"
            class="case-mini-row"
            @click="router.push('/troubleshoot')"
          >
            <div class="case-mini-title">{{ c.title }}</div>
            <el-tag size="small" effect="plain">{{ c.severity }}</el-tag>
          </div>
        </div>
      </div>

      <div class="nl-card">
        <div class="nl-card-header">
          <span class="nl-card-title">最近诊断执行记录</span>
          <el-button text size="small" @click="router.push('/diagnostics')">诊断中心</el-button>
        </div>
        <div v-if="diagStore.history.length === 0" class="empty-tip">
          暂无诊断记录，点击上方“Ping 默认网关”开始首次真实诊断。
        </div>
        <div v-else class="history-mini-list">
          <div
            v-for="h in diagStore.history.slice(0, 5)"
            :key="h.id"
            class="history-mini-row"
            @click="router.push('/diagnostics')"
          >
            <div class="mono history-cmd">{{ h.command_line }}</div>
            <div class="history-meta">
              <span>{{ h.headline }}</span>
              <span class="mono">{{ h.duration_ms }} ms</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.quick-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.kpi-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 14px;
}

.kpi-label {
  font-size: 12px;
  color: var(--nl-text-secondary);
}

.kpi-value {
  margin-top: 8px;
  font-size: 20px;
  font-weight: 700;
  color: var(--nl-text-primary);
}

.kpi-meta {
  margin-top: 6px;
  font-size: 12px;
  color: var(--nl-text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.main-grid {
  display: grid;
  grid-template-columns: 1.45fr 1fr;
  gap: 14px;
}

.bottom-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 14px;
}

.adapter-list,
.stage-mini-list,
.case-mini-list,
.history-mini-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.adapter-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
  border-radius: 8px;
  background: var(--nl-bg-elevated);
  border: 1px solid var(--nl-border);
}

.adapter-name {
  font-size: 13px;
  font-weight: 600;
}

.adapter-desc {
  font-size: 11.5px;
  color: var(--nl-text-muted);
}

.adapter-stats {
  text-align: right;
  font-size: 12.5px;
}

.adapter-stats .sub {
  font-size: 11px;
  color: var(--nl-text-secondary);
}

.stage-mini-list {
  margin-top: 12px;
}

.stage-mini-item {
  display: flex;
  justify-content: space-between;
  font-size: 12.5px;
  color: var(--nl-text-secondary);
}

.case-mini-row,
.history-mini-row {
  padding: 8px 10px;
  border-radius: 8px;
  background: var(--nl-bg-elevated);
  border: 1px solid var(--nl-border);
  cursor: pointer;
}

.case-mini-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.case-mini-title {
  font-size: 12.5px;
  font-weight: 500;
}

.history-cmd {
  font-size: 12px;
  color: var(--nl-accent);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.history-meta {
  margin-top: 3px;
  display: flex;
  justify-content: space-between;
  font-size: 11.5px;
  color: var(--nl-text-secondary);
}

.empty-tip {
  color: var(--nl-text-muted);
  font-size: 13px;
  padding: 18px 0;
}

@media (max-width: 1200px) {
  .kpi-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .main-grid,
  .bottom-grid {
    grid-template-columns: 1fr;
  }
}
</style>
