<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { VideoPlay, CircleClose, Delete, Clock, WarningFilled } from '@element-plus/icons-vue'
import TerminalOutput from '@/components/common/TerminalOutput.vue'
import MonacoCommandBox from '@/components/common/MonacoCommandBox.vue'
import { COMMAND_GUIDES } from '@/data/commands'
import { useDiagnosticsStore } from '@/stores/diagnostics'
import type { DiagnosticRequest, DiagnosticToolId, DnsRecordType } from '@/types/diagnostics'

const diagStore = useDiagnosticsStore()

const form = reactive({
  pingTarget: '223.5.5.5',
  pingCount: 4,
  pingTimeout: 2000,
  pingIpVersion: 'auto' as 'auto' | 'v4' | 'v6',
  pingSize: 32,

  tracertTarget: '223.5.5.5',
  tracertHops: 20,
  tracertResolve: false,
  tracertTimeout: 2000,

  pathpingTarget: '223.5.5.5',
  pathpingHops: 15,
  pathpingQueries: 10,

  nslookupDomain: 'www.baidu.com',
  nslookupDns: '',
  nslookupType: 'A' as DnsRecordType,

  ipconfigMode: 'all' as 'summary' | 'all' | 'display_dns' | 'flush_dns',
  routeMode: 'print_ipv4' as 'print_all' | 'print_ipv4' | 'print_ipv6',

  netstatProto: 'tcp' as 'all' | 'tcp' | 'udp',
  netstatPid: true,
  netstatNumeric: true,

  tncTarget: '223.5.5.5',
  tncPort: 53 as number | undefined,
  tncDiagnoseRouting: false,

  psTcpState: 'Listen',
  psTcpPort: undefined as number | undefined,
})

const historyFilter = ref<string>('all')

const activeGuide = computed(() =>
  COMMAND_GUIDES.find((g) => g.id === diagStore.activeTool) || COMMAND_GUIDES[0]
)

function applyPreset(req: DiagnosticRequest) {
  diagStore.activeTool = req.tool
  switch (req.tool) {
    case 'ping':
      form.pingTarget = req.target
      form.pingCount = req.count
      form.pingTimeout = req.timeout_ms
      form.pingIpVersion = req.ipv4_only ? 'v4' : req.ipv6_only ? 'v6' : 'auto'
      form.pingSize = req.packet_size ?? 32
      break
    case 'tracert':
      form.tracertTarget = req.target
      form.tracertHops = req.max_hops
      form.tracertResolve = req.resolve_names
      form.tracertTimeout = req.timeout_ms
      break
    case 'pathping':
      form.pathpingTarget = req.target
      form.pathpingHops = req.max_hops
      form.pathpingQueries = req.queries
      break
    case 'nslookup':
      form.nslookupDomain = req.domain
      form.nslookupDns = req.dns_server ?? ''
      form.nslookupType = req.record_type
      break
    case 'ipconfig':
      form.ipconfigMode = req.mode
      break
    case 'route':
      form.routeMode = req.mode
      break
    case 'netstat':
      form.netstatProto = req.proto
      form.netstatPid = req.show_pid
      form.netstatNumeric = req.numeric
      break
    case 'test_net_connection':
      form.tncTarget = req.target
      form.tncPort = req.port ?? undefined
      form.tncDiagnoseRouting = req.diagnose_routing
      break
    case 'get_net_tcp_connection':
      form.psTcpState = req.state_filter ?? ''
      form.psTcpPort = req.local_port ?? undefined
      break
  }
}

watch(
  () => diagStore.pendingPreset,
  (preset) => {
    if (preset) {
      applyPreset(preset)
      diagStore.pendingPreset = null
    }
  },
  { immediate: true }
)

function buildRequest(confirmedFlush = false): DiagnosticRequest {
  switch (diagStore.activeTool) {
    case 'ping':
      return {
        tool: 'ping',
        target: form.pingTarget,
        count: form.pingCount,
        timeout_ms: form.pingTimeout,
        ipv4_only: form.pingIpVersion === 'v4',
        ipv6_only: form.pingIpVersion === 'v6',
        packet_size: form.pingSize,
      }
    case 'tracert':
      return {
        tool: 'tracert',
        target: form.tracertTarget,
        max_hops: form.tracertHops,
        resolve_names: form.tracertResolve,
        timeout_ms: form.tracertTimeout,
      }
    case 'pathping':
      return {
        tool: 'pathping',
        target: form.pathpingTarget,
        max_hops: form.pathpingHops,
        resolve_names: false,
        queries: form.pathpingQueries,
      }
    case 'nslookup':
      return {
        tool: 'nslookup',
        domain: form.nslookupDomain,
        dns_server: form.nslookupDns.trim() || null,
        record_type: form.nslookupType,
      }
    case 'ipconfig':
      return {
        tool: 'ipconfig',
        mode: form.ipconfigMode,
        confirmed: confirmedFlush,
      }
    case 'arp':
      return { tool: 'arp', mode: 'list_all' }
    case 'route':
      return { tool: 'route', mode: form.routeMode }
    case 'netstat':
      return {
        tool: 'netstat',
        proto: form.netstatProto,
        show_pid: form.netstatPid,
        numeric: form.netstatNumeric,
      }
    case 'test_net_connection':
      return {
        tool: 'test_net_connection',
        target: form.tncTarget,
        port: form.tncPort || null,
        diagnose_routing: form.tncDiagnoseRouting,
      }
    case 'get_net_tcp_connection':
      return {
        tool: 'get_net_tcp_connection',
        state_filter: form.psTcpState || null,
        local_port: form.psTcpPort || null,
      }
    case 'get_net_ip_configuration':
      return { tool: 'get_net_ip_configuration' }
  }
}

const previewCommandText = computed(() => {
  const req = buildRequest(false)
  switch (req.tool) {
    case 'ping':
      return `ping -n ${req.count} -w ${req.timeout_ms}${req.ipv4_only ? ' -4' : ''}${req.ipv6_only ? ' -6' : ''}${req.packet_size ? ` -l ${req.packet_size}` : ''} ${req.target}`
    case 'tracert':
      return `tracert ${req.resolve_names ? '' : '-d '}-h ${req.max_hops} -w ${req.timeout_ms} ${req.target}`
    case 'pathping':
      return `pathping -n -h ${req.max_hops} -q ${req.queries} ${req.target}`
    case 'nslookup':
      return `nslookup -type=${req.record_type} ${req.domain}${req.dns_server ? ` ${req.dns_server}` : ''}`
    case 'ipconfig':
      return req.mode === 'summary'
        ? 'ipconfig'
        : req.mode === 'all'
          ? 'ipconfig /all'
          : req.mode === 'display_dns'
            ? 'ipconfig /displaydns'
            : 'ipconfig /flushdns   # 状态变更操作：需二次确认'
    case 'arp':
      return 'arp -a'
    case 'route':
      return req.mode === 'print_all'
        ? 'route print'
        : req.mode === 'print_ipv4'
          ? 'route print -4'
          : 'route print -6'
    case 'netstat':
      return `netstat -a${req.numeric ? 'n' : ''}${req.show_pid ? 'o' : ''}${req.proto !== 'all' ? ` -p ${req.proto.toUpperCase()}` : ''}`
    case 'test_net_connection':
      return `Test-NetConnection -ComputerName ${req.target}${req.port ? ` -Port ${req.port}` : ''}${req.diagnose_routing ? ' -DiagnoseRouting' : ''} -InformationLevel Detailed`
    case 'get_net_tcp_connection':
      return `Get-NetTCPConnection${req.state_filter ? ` -State ${req.state_filter}` : ''}${req.local_port ? ` -LocalPort ${req.local_port}` : ''}`
    case 'get_net_ip_configuration':
      return 'Get-NetIPConfiguration -Detailed'
  }
})

async function handleRun() {
  if (diagStore.activeTool === 'ipconfig' && form.ipconfigMode === 'flush_dns') {
    try {
      await ElMessageBox.confirm(
        '执行 ipconfig /flushdns 将清空本机当前 DNS 解析缓存（不影响网卡 IP 与路由配置），确认继续执行吗？',
        '高影响操作二次确认',
        { type: 'warning', confirmButtonText: '确认清空', cancelButtonText: '取消' }
      )
      await diagStore.execute(buildRequest(true))
    } catch {
      ElMessage.info('已取消清空 DNS 缓存')
    }
    return
  }

  await diagStore.execute(buildRequest(false))
}

function loadHistoryToTerminal(rowIndex: number) {
  const row = diagStore.history[rowIndex]
  if (!row) return
  diagStore.liveLines = [
    { stream: 'meta', text: `> ${row.command_line}  [${row.created_at}]` },
    ...row.stdout.split(/\r?\n/).map((t) => ({ stream: 'stdout' as const, text: t })),
    ...(row.stderr
      ? row.stderr.split(/\r?\n/).map((t) => ({ stream: 'stderr' as const, text: t }))
      : []),
  ]
  diagStore.lastResult = {
    execution_id: row.id,
    tool: row.tool,
    command_line: row.command_line,
    target: row.target,
    stdout: row.stdout,
    stderr: row.stderr,
    exit_code: row.exit_code,
    duration_ms: row.duration_ms,
    timed_out: row.status === 'timeout',
    cancelled: row.status === 'cancelled',
    truncated: false,
    parsed_summary: {
      headline: row.headline,
      metrics: [],
      error_hints: row.error_hints,
    },
    created_at: row.created_at,
  }
}

onMounted(() => {
  diagStore.refreshHistory()
})
</script>

<template>
  <div class="nl-page">
    <div class="nl-page-header">
      <div>
        <h1 class="nl-page-title">网络诊断中心</h1>
        <p class="nl-page-subtitle">
          所有命令均经 Rust 白名单参数校验后由系统直接拉起原生进程执行，绝不暴露任意 Shell
        </p>
      </div>
      <div class="tool-selector">
        <el-tag type="success" effect="dark">白名单安全沙箱已启用</el-tag>
      </div>
    </div>

    <div class="diag-layout">
      <!-- 左侧工具切换列表 -->
      <div class="nl-card tool-rail">
        <div class="rail-title">诊断工具集 (11 项)</div>
        <button
          v-for="guide in COMMAND_GUIDES"
          :key="guide.id"
          class="tool-btn"
          :class="{ active: diagStore.activeTool === guide.id }"
          @click="diagStore.activeTool = guide.id as DiagnosticToolId"
        >
          <span class="mono tool-name">{{ guide.name }}</span>
          <span class="tool-cat">{{ guide.category }}</span>
        </button>
      </div>

      <!-- 中右主工作区 -->
      <div class="diag-main">
        <!-- 参数表单 + 命令说明 + Monaco 预览 -->
        <div class="nl-card">
          <div class="nl-card-header">
            <div>
              <span class="nl-card-title mono">{{ activeGuide.name }}</span>
              <p class="guide-desc">{{ activeGuide.summary }}</p>
            </div>
            <div class="run-btns">
              <el-button
                v-if="diagStore.running"
                type="danger"
                :icon="CircleClose"
                @click="diagStore.cancelCurrent()"
              >
                中止命令
              </el-button>
              <el-button
                v-else
                type="primary"
                :icon="VideoPlay"
                @click="handleRun"
              >
                一键执行
              </el-button>
            </div>
          </div>

          <!-- 各命令专属参数表单 -->
          <el-form label-position="top" class="param-form">
            <template v-if="diagStore.activeTool === 'ping'">
              <div class="form-row">
                <el-form-item label="目标主机或 IP">
                  <el-input v-model="form.pingTarget" placeholder="如 223.5.5.5 或 www.baidu.com" />
                </el-form-item>
                <el-form-item label="发送次数 (-n)">
                  <el-input-number v-model="form.pingCount" :min="1" :max="20" />
                </el-form-item>
                <el-form-item label="超时毫秒 (-w)">
                  <el-input-number v-model="form.pingTimeout" :min="200" :max="10000" :step="500" />
                </el-form-item>
                <el-form-item label="协议栈">
                  <el-select v-model="form.pingIpVersion" style="width: 120px">
                    <el-option label="自动" value="auto" />
                    <el-option label="仅 IPv4" value="v4" />
                    <el-option label="仅 IPv6" value="v6" />
                  </el-select>
                </el-form-item>
                <el-form-item label="包大小 (-l)">
                  <el-input-number v-model="form.pingSize" :min="8" :max="1472" />
                </el-form-item>
              </div>
            </template>

            <template v-else-if="diagStore.activeTool === 'tracert'">
              <div class="form-row">
                <el-form-item label="目标主机或 IP">
                  <el-input v-model="form.tracertTarget" />
                </el-form-item>
                <el-form-item label="最大跳数 (-h)">
                  <el-input-number v-model="form.tracertHops" :min="1" :max="64" />
                </el-form-item>
                <el-form-item label="单跳超时 ms (-w)">
                  <el-input-number v-model="form.tracertTimeout" :min="500" :max="10000" :step="500" />
                </el-form-item>
                <el-form-item label="反向域名解析">
                  <el-switch v-model="form.tracertResolve" active-text="解析主机名" inactive-text="-d 加速" />
                </el-form-item>
              </div>
            </template>

            <template v-else-if="diagStore.activeTool === 'pathping'">
              <div class="form-row">
                <el-form-item label="目标主机或 IP">
                  <el-input v-model="form.pathpingTarget" />
                </el-form-item>
                <el-form-item label="最大跳数 (-h)">
                  <el-input-number v-model="form.pathpingHops" :min="1" :max="64" />
                </el-form-item>
                <el-form-item label="每跳探测次数 (-q)">
                  <el-input-number v-model="form.pathpingQueries" :min="5" :max="100" />
                </el-form-item>
              </div>
            </template>

            <template v-else-if="diagStore.activeTool === 'nslookup'">
              <div class="form-row">
                <el-form-item label="查询域名">
                  <el-input v-model="form.nslookupDomain" placeholder="www.baidu.com" />
                </el-form-item>
                <el-form-item label="记录类型 (-type)">
                  <el-select v-model="form.nslookupType" style="width: 120px">
                    <el-option v-for="t in ['A', 'AAAA', 'CNAME', 'MX', 'NS', 'TXT', 'PTR', 'SOA']" :key="t" :label="t" :value="t" />
                  </el-select>
                </el-form-item>
                <el-form-item label="指定 DNS 服务器 (可选)">
                  <el-input v-model="form.nslookupDns" placeholder="留空使用本机默认 DNS，如 223.5.5.5" />
                </el-form-item>
              </div>
            </template>

            <template v-else-if="diagStore.activeTool === 'ipconfig'">
              <el-radio-group v-model="form.ipconfigMode">
                <el-radio-button value="summary">概要 (ipconfig)</el-radio-button>
                <el-radio-button value="all">完整配置 (/all)</el-radio-button>
                <el-radio-button value="display_dns">查看 DNS 缓存 (/displaydns)</el-radio-button>
                <el-radio-button value="flush_dns">清空 DNS 缓存 (/flushdns)</el-radio-button>
              </el-radio-group>
            </template>

            <template v-else-if="diagStore.activeTool === 'route'">
              <el-radio-group v-model="form.routeMode">
                <el-radio-button value="print_all">全部路由 (route print)</el-radio-button>
                <el-radio-button value="print_ipv4">仅 IPv4 (-4)</el-radio-button>
                <el-radio-button value="print_ipv6">仅 IPv6 (-6)</el-radio-button>
              </el-radio-group>
            </template>

            <template v-else-if="diagStore.activeTool === 'netstat'">
              <div class="form-row">
                <el-form-item label="协议筛选">
                  <el-select v-model="form.netstatProto" style="width: 130px">
                    <el-option label="全部 (TCP/UDP)" value="all" />
                    <el-option label="仅 TCP" value="tcp" />
                    <el-option label="仅 UDP" value="udp" />
                  </el-select>
                </el-form-item>
                <el-form-item label="显示 PID (-o)">
                  <el-switch v-model="form.netstatPid" />
                </el-form-item>
                <el-form-item label="纯数字显示 (-n)">
                  <el-switch v-model="form.netstatNumeric" />
                </el-form-item>
              </div>
            </template>

            <template v-else-if="diagStore.activeTool === 'test_net_connection'">
              <div class="form-row">
                <el-form-item label="目标主机或 IP">
                  <el-input v-model="form.tncTarget" />
                </el-form-item>
                <el-form-item label="TCP 端口 (与路由诊断互斥)">
                  <el-input-number
                    v-model="form.tncPort"
                    :min="1"
                    :max="65535"
                    placeholder="如 80 / 8090"
                    :disabled="form.tncDiagnoseRouting"
                  />
                </el-form-item>
                <el-form-item label="纯路由选路诊断">
                  <el-switch
                    v-model="form.tncDiagnoseRouting"
                    active-text="-DiagnoseRouting"
                    @change="(val: string | number | boolean) => { if (val) form.tncPort = undefined }"
                  />
                </el-form-item>
              </div>
            </template>

            <template v-else-if="diagStore.activeTool === 'get_net_tcp_connection'">
              <div class="form-row">
                <el-form-item label="连接状态筛选 (-State)">
                  <el-select v-model="form.psTcpState" clearable placeholder="全部状态" style="width: 160px">
                    <el-option label="Listen (监听)" value="Listen" />
                    <el-option label="Established (已建立)" value="Established" />
                    <el-option label="TimeWait" value="TimeWait" />
                    <el-option label="CloseWait" value="CloseWait" />
                  </el-select>
                </el-form-item>
                <el-form-item label="本地端口 (-LocalPort)">
                  <el-input-number v-model="form.psTcpPort" :min="1" :max="65535" placeholder="留空查全部" />
                </el-form-item>
              </div>
            </template>

            <template v-else>
              <div class="no-param-tip">此命令为只读无参数系统查询，直接点击右上角“一键执行”即可。</div>
            </template>
          </el-form>

          <div class="monaco-preview">
            <div class="preview-label">将执行的受控命令预览（Monaco Editor 只读校验视图）：</div>
            <MonacoCommandBox :model-value="previewCommandText" height="58px" />
          </div>
        </div>

        <!-- 实时终端 + 结果解析与错误分析 -->
        <div class="result-split">
          <TerminalOutput
            :lines="diagStore.liveLines"
            :running="diagStore.running"
            :command-line="diagStore.lastResult?.command_line || previewCommandText"
          />

          <div class="nl-card analysis-card">
            <div class="nl-card-header">
              <span class="nl-card-title">结果解析与错因诊断</span>
              <span v-if="diagStore.lastResult" class="mono duration-tag">
                耗时 {{ diagStore.lastResult.duration_ms }} ms
              </span>
            </div>
            <template v-if="diagStore.lastResult">
              <div class="summary-headline">{{ diagStore.lastResult.parsed_summary.headline }}</div>
              <div v-if="diagStore.lastResult.parsed_summary.metrics.length" class="metrics-row">
                <div
                  v-for="m in diagStore.lastResult.parsed_summary.metrics"
                  :key="m.label"
                  class="metric-chip"
                >
                  <span class="m-k">{{ m.label }}</span>
                  <span class="m-v mono">{{ m.value }}</span>
                </div>
              </div>
              <div v-if="diagStore.lastResult.parsed_summary.error_hints.length" class="hints-box">
                <div
                  v-for="(hint, idx) in diagStore.lastResult.parsed_summary.error_hints"
                  :key="idx"
                  class="hint-item"
                >
                  <el-icon><WarningFilled /></el-icon>
                  <span>{{ hint }}</span>
                </div>
              </div>
              <div v-else class="ok-hint">未检测到典型异常特征，命令执行过程正常。</div>
            </template>
            <div v-else class="empty-tip">执行命令后将在此生成结构化指标与常见故障排障提示。</div>
          </div>
        </div>

        <!-- 历史记录面板 -->
        <div class="nl-card">
          <div class="nl-card-header">
            <span class="nl-card-title">
              <el-icon><Clock /></el-icon>
              本地 SQLite 执行历史 ({{ diagStore.history.length }})
            </span>
            <div style="display: flex; gap: 8px; align-items: center">
              <el-select
                v-model="historyFilter"
                size="small"
                style="width: 150px"
                @change="diagStore.refreshHistory(historyFilter)"
              >
                <el-option label="全部命令" value="all" />
                <el-option v-for="g in COMMAND_GUIDES" :key="g.id" :label="g.name" :value="g.id" />
              </el-select>
              <el-button
                size="small"
                type="danger"
                plain
                :icon="Delete"
                @click="diagStore.clearAllHistory()"
              >
                清空历史
              </el-button>
            </div>
          </div>

          <el-table :data="diagStore.history" size="small" max-height="220" stripe>
            <el-table-column prop="created_at" label="执行时间" width="165" class-name="mono" />
            <el-table-column prop="command_line" label="命令" min-width="230" class-name="mono" />
            <el-table-column prop="headline" label="解析结论" min-width="200" />
            <el-table-column prop="duration_ms" label="耗时 (ms)" width="100" class-name="mono" />
            <el-table-column label="操作" width="100" fixed="right">
              <template #default="{ $index }">
                <el-button size="small" text type="primary" @click="loadHistoryToTerminal($index)">
                  回放输出
                </el-button>
              </template>
            </el-table-column>
          </el-table>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.diag-layout {
  display: grid;
  grid-template-columns: 220px 1fr;
  gap: 14px;
  align-items: start;
}

.tool-rail {
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.rail-title {
  font-size: 12px;
  font-weight: 600;
  color: var(--nl-text-muted);
  padding: 4px 6px 8px;
}

.tool-btn {
  border: 1px solid transparent;
  background: transparent;
  color: var(--nl-text-secondary);
  padding: 8px 10px;
  border-radius: 8px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 12.5px;
}

.tool-btn:hover {
  background: var(--nl-bg-elevated);
  color: var(--nl-text-primary);
}

.tool-btn.active {
  background: var(--nl-accent-soft);
  border-color: rgba(56, 189, 248, 0.35);
  color: var(--nl-accent);
  font-weight: 600;
}

.tool-cat {
  font-size: 11px;
  color: var(--nl-text-muted);
}

.diag-main {
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-width: 0;
}

.guide-desc {
  margin: 4px 0 0;
  font-size: 12.5px;
  color: var(--nl-text-secondary);
}

.form-row {
  display: flex;
  flex-wrap: wrap;
  gap: 12px 16px;
}

.no-param-tip {
  font-size: 13px;
  color: var(--nl-text-secondary);
  padding: 6px 0 12px;
}

.monaco-preview {
  margin-top: 8px;
}

.preview-label {
  font-size: 11.5px;
  color: var(--nl-text-muted);
  margin-bottom: 6px;
}

.result-split {
  display: grid;
  grid-template-columns: 1.55fr 1fr;
  gap: 14px;
}

.duration-tag {
  font-size: 12px;
  color: var(--nl-accent);
}

.summary-headline {
  font-size: 14.5px;
  font-weight: 600;
  margin-bottom: 10px;
}

.metrics-row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-bottom: 12px;
}

.metric-chip {
  padding: 6px 10px;
  border-radius: 8px;
  background: var(--nl-bg-elevated);
  border: 1px solid var(--nl-border);
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.m-k {
  font-size: 11px;
  color: var(--nl-text-muted);
}

.m-v {
  font-size: 13px;
  font-weight: 600;
}

.hints-box {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.hint-item {
  display: flex;
  gap: 8px;
  align-items: flex-start;
  padding: 10px;
  border-radius: 8px;
  background: rgba(245, 158, 11, 0.12);
  border: 1px solid rgba(245, 158, 11, 0.3);
  color: var(--nl-warning);
  font-size: 12.5px;
  line-height: 1.5;
}

.ok-hint {
  font-size: 12.5px;
  color: var(--nl-success);
}

.empty-tip {
  font-size: 12.5px;
  color: var(--nl-text-muted);
}

@media (max-width: 1280px) {
  .diag-layout,
  .result-split {
    grid-template-columns: 1fr;
  }
}
</style>
