<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { Refresh, Search } from '@element-plus/icons-vue'
import { networkApi } from '@/api/network'
import { isTauriRuntime } from '@/api/tauri'
import { formatBytesTotal, formatLinkSpeed } from '@/utils/format'
import type { ArpEntry, NetworkAdapterInfo, RouteEntry } from '@/types/network'

const activeTab = ref<'adapters' | 'routes' | 'arp'>('adapters')
const loading = ref(false)
const errorMsg = ref<string | null>(null)
const searchText = ref('')
const showLoopback = ref(false)

const adapters = ref<NetworkAdapterInfo[]>([])
const routes = ref<RouteEntry[]>([])
const arpEntries = ref<ArpEntry[]>([])

const filteredAdapters = computed(() =>
  adapters.value.filter((a) => {
    if (!showLoopback.value && a.is_loopback) return false
    const q = searchText.value.trim().toLowerCase()
    if (!q) return true
    return (
      a.name.toLowerCase().includes(q) ||
      a.description.toLowerCase().includes(q) ||
      a.mac_address.toLowerCase().includes(q) ||
      a.ipv4_addresses.some((ip) => ip.address.includes(q))
    )
  })
)

const filteredRoutes = computed(() => {
  const q = searchText.value.trim().toLowerCase()
  if (!q) return routes.value
  return routes.value.filter(
    (r) =>
      r.destination.includes(q) ||
      r.gateway.includes(q) ||
      r.netmask.includes(q) ||
      String(r.interface_index).includes(q)
  )
})

const filteredArp = computed(() => {
  const q = searchText.value.trim().toLowerCase()
  if (!q) return arpEntries.value
  return arpEntries.value.filter(
    (e) =>
      e.ip_address.includes(q) ||
      e.mac_address.toLowerCase().includes(q) ||
      e.entry_type.toLowerCase().includes(q)
  )
})

async function refreshAll() {
  if (!isTauriRuntime()) {
    errorMsg.value = '当前为浏览器预览模式，需在 Windows Tauri 客户端中调用 Win32 IP Helper API 读取真实网卡、路由与 ARP。'
    return
  }
  loading.value = true
  errorMsg.value = null
  try {
    const [aList, rList, arpList] = await Promise.all([
      networkApi.getAdapters(),
      networkApi.getRoutes(),
      networkApi.getArpEntries(),
    ])
    adapters.value = aList
    routes.value = rList
    arpEntries.value = arpList
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

onMounted(refreshAll)
</script>

<template>
  <div class="nl-page">
    <div class="nl-page-header">
      <div>
        <h1 class="nl-page-title">网络信息中心</h1>
        <p class="nl-page-subtitle">
          直调 Windows IP Helper API（GetAdaptersAddresses / GetIpForwardTable / GetIpNetTable）获取本机真实网络参数
        </p>
      </div>
      <div class="toolbar-right">
        <el-input
          v-model="searchText"
          placeholder="搜索 IP / MAC / 网关 / 网卡名称..."
          clearable
          style="width: 260px"
          :prefix-icon="Search"
        />
        <el-button type="primary" :icon="Refresh" :loading="loading" @click="refreshAll">
          重新读取本机
        </el-button>
      </div>
    </div>

    <el-alert v-if="errorMsg" type="warning" show-icon :closable="false" :title="errorMsg" />

    <el-tabs v-model="activeTab" class="nl-tabs">
      <el-tab-pane :label="`网络适配器 (${filteredAdapters.length})`" name="adapters">
        <div class="filter-bar">
          <el-switch v-model="showLoopback" active-text="显示 Loopback 回环网卡" />
        </div>
        <div class="adapter-grid">
          <div v-for="nic in filteredAdapters" :key="nic.index" class="nl-card nic-card">
            <div class="nic-head">
              <div>
                <div class="nic-title">
                  {{ nic.name }}
                  <el-tag size="small" :type="nic.status === 'Up' ? 'success' : 'info'">
                    {{ nic.status }}
                  </el-tag>
                  <el-tag size="small" effect="plain">{{ nic.adapter_type }}</el-tag>
                </div>
                <div class="nic-desc">{{ nic.description }} (IfIndex: {{ nic.index }})</div>
              </div>
              <el-tag :type="nic.dhcp_enabled ? 'primary' : 'warning'" size="small">
                {{ nic.dhcp_enabled ? 'DHCP 动态' : '静态配置 / 未启用 DHCP' }}
              </el-tag>
            </div>

            <div class="nic-kv-grid">
              <div class="kv">
                <span class="k">MAC 地址</span>
                <span class="v mono">{{ nic.mac_address }}</span>
              </div>
              <div class="kv">
                <span class="k">链路速率</span>
                <span class="v mono">{{ formatLinkSpeed(nic.transmit_link_speed_bps) }}</span>
              </div>
              <div class="kv">
                <span class="k">IPv4 与子网掩码</span>
                <span class="v mono">
                  <template v-if="nic.ipv4_addresses.length">
                    <div v-for="ip4 in nic.ipv4_addresses" :key="ip4.address">
                      {{ ip4.address }}/{{ ip4.prefix_length }} ({{ ip4.subnet_mask }})
                    </div>
                  </template>
                  <template v-else>-</template>
                </span>
              </div>
              <div class="kv">
                <span class="k">默认网关</span>
                <span class="v mono">{{ nic.gateways.join(', ') || '-' }}</span>
              </div>
              <div class="kv">
                <span class="k">DNS 服务器</span>
                <span class="v mono">{{ nic.dns_servers.join(', ') || '-' }}</span>
              </div>
              <div class="kv">
                <span class="k">累计收发流量</span>
                <span class="v mono">
                  收 {{ formatBytesTotal(nic.rx_bytes) }} / 发 {{ formatBytesTotal(nic.tx_bytes) }}
                </span>
              </div>
              <div class="kv full">
                <span class="k">IPv6 地址</span>
                <span class="v mono">{{ nic.ipv6_addresses.join(' | ') || '-' }}</span>
              </div>
            </div>
          </div>
        </div>
      </el-tab-pane>

      <el-tab-pane :label="`IPv4 路由表 (${filteredRoutes.length})`" name="routes">
        <div class="nl-card">
          <el-table :data="filteredRoutes" stripe max-height="560" style="width: 100%">
            <el-table-column prop="destination" label="目标网络" min-width="140" class-name="mono" />
            <el-table-column prop="netmask" label="子网掩码" min-width="140" class-name="mono" />
            <el-table-column prop="gateway" label="下一跳网关" min-width="140" class-name="mono" />
            <el-table-column prop="interface_index" label="接口索引" width="100" class-name="mono" />
            <el-table-column prop="metric" label="跃点数 Metric" width="120" sortable class-name="mono" />
            <el-table-column prop="route_type" label="路由类型" width="150" />
            <el-table-column prop="protocol" label="来源协议" width="140" />
          </el-table>
        </div>
      </el-tab-pane>

      <el-tab-pane :label="`ARP 缓存表 (${filteredArp.length})`" name="arp">
        <div class="nl-card">
          <el-table :data="filteredArp" stripe max-height="560" style="width: 100%">
            <el-table-column prop="ip_address" label="IPv4 地址" min-width="160" class-name="mono" />
            <el-table-column prop="mac_address" label="MAC 物理地址" min-width="190" class-name="mono" />
            <el-table-column prop="interface_index" label="接口索引" width="110" class-name="mono" />
            <el-table-column prop="entry_type" label="缓存类型" width="160" />
          </el-table>
        </div>
      </el-tab-pane>
    </el-tabs>
  </div>
</template>

<style scoped>
.toolbar-right {
  display: flex;
  align-items: center;
  gap: 10px;
}

.filter-bar {
  margin-bottom: 12px;
}

.adapter-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 14px;
}

.nic-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
  padding-bottom: 10px;
  border-bottom: 1px solid var(--nl-border);
}

.nic-title {
  font-size: 14.5px;
  font-weight: 700;
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.nic-desc {
  margin-top: 4px;
  font-size: 12px;
  color: var(--nl-text-muted);
}

.nic-kv-grid {
  margin-top: 12px;
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px 14px;
}

.kv {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.kv.full {
  grid-column: 1 / -1;
}

.kv .k {
  font-size: 11.5px;
  color: var(--nl-text-muted);
}

.kv .v {
  font-size: 12.5px;
  color: var(--nl-text-primary);
  word-break: break-all;
}

@media (max-width: 1200px) {
  .adapter-grid {
    grid-template-columns: 1fr;
  }
}
</style>
