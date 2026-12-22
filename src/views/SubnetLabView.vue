<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ElMessage } from 'element-plus'
import { analyzeSubnet, maskToPrefix, splitSubnets } from '@/utils/subnet'
import { useLearningStore } from '@/stores/learning'
import { isTauriRuntime } from '@/api/tauri'

const learningStore = useLearningStore()
const activeTab = ref<'calc' | 'quiz' | 'protocol'>('calc')

// 1. IP 子网计算器状态
const ipInput = ref('192.168.10.25')
const prefixInput = ref(24)
const maskInput = ref('255.255.255.0')
const targetSplitPrefix = ref(26)

watch(prefixInput, (p) => {
  const res = analyzeSubnet('0.0.0.0', p)
  if (res) maskInput.value = res.subnetMask
  if (targetSplitPrefix.value <= p) {
    targetSplitPrefix.value = Math.min(30, p + 2)
  }
})

function onMaskManualChange(val: string) {
  const p = maskToPrefix(val)
  if (p !== null) {
    prefixInput.value = p
  }
}

const analysis = computed(() => analyzeSubnet(ipInput.value, prefixInput.value))
const splitList = computed(() => {
  if (!analysis.value || targetSplitPrefix.value < prefixInput.value) return []
  return splitSubnets(ipInput.value, prefixInput.value, targetSplitPrefix.value, 64)
})

const binaryBits = computed(() => {
  if (!analysis.value) return []
  const raw = analysis.value.ipBinary.replace(/\./g, '')
  return raw.split('').map((bit, i) => ({
    bit,
    isNetwork: i < analysis.value!.prefix,
    sep: i > 0 && i % 8 === 0,
  }))
})

// 2. 子网划分实验考核
interface SubnetChallenge {
  id: string
  prompt: string
  cidr: string
  expectedNetwork: string
  expectedBroadcast: string
  expectedHosts: number
}

const challenges: SubnetChallenge[] = [
  {
    id: 'sub-1',
    prompt: '某企业分配内网地址 192.168.20.77/26，请计算其网络号、广播地址与可用主机数：',
    cidr: '192.168.20.77/26',
    expectedNetwork: '192.168.20.64',
    expectedBroadcast: '192.168.20.127',
    expectedHosts: 62,
  },
  {
    id: 'sub-2',
    prompt: '某服务器网段为 10.16.5.200/22，请计算其网络号、广播地址与可用主机数：',
    cidr: '10.16.5.200/22',
    expectedNetwork: '10.16.4.0',
    expectedBroadcast: '10.16.7.255',
    expectedHosts: 1022,
  },
]

const challengeIdx = ref(0)
const ansNetwork = ref('')
const ansBroadcast = ref('')
const ansHosts = ref<number | undefined>(undefined)
const challengeFeedback = ref<string | null>(null)

const currentChallenge = computed(() => challenges[challengeIdx.value])

async function gradeChallenge() {
  const c = currentChallenge.value
  let score = 0
  if (ansNetwork.value.trim() === c.expectedNetwork) score += 35
  if (ansBroadcast.value.trim() === c.expectedBroadcast) score += 35
  if (ansHosts.value === c.expectedHosts) score += 30

  challengeFeedback.value =
    score === 100
      ? `满分通过 (100 分)！网络号 ${c.expectedNetwork}，广播 ${c.expectedBroadcast}，可用主机 ${c.expectedHosts} 台。`
      : `本次得分 ${score} 分。参考答案：网络号 ${c.expectedNetwork}，广播地址 ${c.expectedBroadcast}，可用主机数 ${c.expectedHosts}。`

  if (isTauriRuntime()) {
    try {
      await learningStore.saveLabScore(`subnet-${c.id}`, 'subnet_lab', score, {
        cidr: c.cidr,
        ansNetwork: ansNetwork.value,
        ansBroadcast: ansBroadcast.value,
        ansHosts: ansHosts.value,
      })
      ElMessage.success(`实验成绩 (${score} 分) 已存入本地 SQLite`)
    } catch {
      // ignore
    }
  }
}

// 3. TCP 三次握手 / 四次挥手交互模拟
const protoMode = ref<'handshake' | 'teardown'>('handshake')
const protoStep = ref(0)

const handshakeSteps = [
  {
    dir: 'Client → Server',
    packet: 'SYN=1, seq=100',
    clientState: 'SYN_SENT',
    serverState: 'LISTEN → SYN_RCVD',
    note: '客户端主动发送 SYN 报文请求建立连接，消耗 1 个序列号。',
  },
  {
    dir: 'Server → Client',
    packet: 'SYN=1, ACK=1, seq=300, ack=101',
    clientState: 'SYN_SENT',
    serverState: 'SYN_RCVD',
    note: '服务端同意连接，确认客户端 seq+1 (ack=101) 并同步自己的初始序列号 seq=300。',
  },
  {
    dir: 'Client → Server',
    packet: 'ACK=1, seq=101, ack=301',
    clientState: 'ESTABLISHED',
    serverState: 'ESTABLISHED',
    note: '客户端确认服务端序列号 (ack=301)，双方进入 ESTABLISHED 状态，开始可靠数据传输。',
  },
]

const teardownSteps = [
  {
    dir: 'Client → Server',
    packet: 'FIN=1, seq=500, ack=800',
    clientState: 'FIN_WAIT_1',
    serverState: 'ESTABLISHED → CLOSE_WAIT',
    note: '客户端数据发送完毕主动请求关闭，发送 FIN；服务端收到后进入 CLOSE_WAIT。',
  },
  {
    dir: 'Server → Client',
    packet: 'ACK=1, seq=800, ack=501',
    clientState: 'FIN_WAIT_2',
    serverState: 'CLOSE_WAIT',
    note: '服务端先回复 ACK 确认收到 FIN，同时继续把尚未发完的数据传输给客户端。',
  },
  {
    dir: 'Server → Client',
    packet: 'FIN=1, ACK=1, seq=850, ack=501',
    clientState: 'FIN_WAIT_2',
    serverState: 'LAST_ACK',
    note: '服务端数据也全部发完，向客户端发送 FIN 报文请求关闭反向通道。',
  },
  {
    dir: 'Client → Server',
    packet: 'ACK=1, seq=501, ack=851',
    clientState: 'TIME_WAIT (2MSL) → CLOSED',
    serverState: 'CLOSED',
    note: '客户端回复最后一个 ACK 并等待 2MSL（确保最后一个 ACK 到达且旧报文在网络中消逝）。',
  },
]

const activeProtoSteps = computed(() =>
  protoMode.value === 'handshake' ? handshakeSteps : teardownSteps
)
</script>

<template>
  <div class="nl-page">
    <div class="nl-page-header">
      <div>
        <h1 class="nl-page-title">交互式网络实验室</h1>
        <p class="nl-page-subtitle">
          IPv4/CIDR 子网计算与拆分子网、实验评分落库、TCP 三次握手与四次挥手协议模拟
        </p>
      </div>
    </div>

    <el-tabs v-model="activeTab">
      <!-- Tab 1: IP 子网计算器 -->
      <el-tab-pane label="IP 与子网划分计算器" name="calc">
        <div class="nl-card">
          <div class="calc-inputs">
            <div class="input-col">
              <label>IPv4 地址</label>
              <el-input v-model="ipInput" class="mono" placeholder="192.168.10.25" />
            </div>
            <div class="input-col">
              <label>CIDR 前缀长度 (/{{ prefixInput }})</label>
              <el-slider v-model="prefixInput" :min="0" :max="32" show-input />
            </div>
            <div class="input-col">
              <label>子网掩码</label>
              <el-input
                v-model="maskInput"
                class="mono"
                @change="onMaskManualChange"
              />
            </div>
          </div>

          <el-alert
            v-if="!analysis"
            type="error"
            title="请输入合法的 IPv4 地址与子网掩码（例如 192.168.10.25 /24）"
            :closable="false"
          />

          <template v-else>
            <div class="result-grid">
              <div class="res-box">
                <span>网络地址 (Network)</span>
                <strong class="mono">{{ analysis.networkAddress }}/{{ analysis.prefix }}</strong>
              </div>
              <div class="res-box">
                <span>广播地址 (Broadcast)</span>
                <strong class="mono">{{ analysis.broadcastAddress }}</strong>
              </div>
              <div class="res-box">
                <span>可用主机范围</span>
                <strong class="mono">{{ analysis.firstHost }} ~ {{ analysis.lastHost }}</strong>
              </div>
              <div class="res-box">
                <span>可用主机数 / 总地址数</span>
                <strong class="mono">{{ analysis.usableHosts.toLocaleString() }} / {{ analysis.totalAddresses.toLocaleString() }}</strong>
              </div>
              <div class="res-box">
                <span>反掩码 (Wildcard / ACL)</span>
                <strong class="mono">{{ analysis.wildcardMask }}</strong>
              </div>
              <div class="res-box">
                <span>地址分类与归属</span>
                <strong>{{ analysis.ipClass }} · {{ analysis.scopeLabel }}</strong>
              </div>
            </div>

            <!-- 32 位网络位 vs 主机位可视化 -->
            <div class="bit-panel">
              <div class="bit-title">
                32 位二进制网络位 (蓝色 {{ analysis.prefix }} 位) 与主机位 (绿色 {{ 32 - analysis.prefix }} 位) 划分：
              </div>
              <div class="bit-row mono">
                <template v-for="(b, idx) in binaryBits" :key="idx">
                  <span v-if="b.sep" class="bit-dot">.</span>
                  <span class="bit-cell" :class="b.isNetwork ? 'net-bit' : 'host-bit'">
                    {{ b.bit }}
                  </span>
                </template>
              </div>
              <div class="bit-sub mono">
                子网掩码二进制：{{ analysis.maskBinary }} &nbsp;|&nbsp; 十六进制：{{ analysis.ipHex }}
              </div>
            </div>
          </template>
        </div>

        <!-- 子网划分表 -->
        <div v-if="analysis" class="nl-card" style="margin-top: 14px">
          <div class="nl-card-header">
            <span class="nl-card-title">子网划分模拟器 (Subnet Splitting)</span>
            <div style="display: flex; align-items: center; gap: 10px">
              <span style="font-size: 12.5px">划分子网掩码：</span>
              <el-input-number
                v-model="targetSplitPrefix"
                :min="Math.min(32, prefixInput)"
                :max="32"
                size="small"
              />
              <el-tag size="small">
                共 {{ Math.pow(2, Math.max(0, targetSplitPrefix - prefixInput)) }} 个子网（最多展示前 64 个）
              </el-tag>
            </div>
          </div>

          <el-table :data="splitList" size="small" stripe max-height="340">
            <el-table-column prop="index" label="#" width="55" class-name="mono" />
            <el-table-column prop="cidr" label="子网 CIDR" min-width="150" class-name="mono" />
            <el-table-column prop="subnetMask" label="子网掩码" min-width="140" class-name="mono" />
            <el-table-column label="可用主机范围" min-width="240" class-name="mono">
              <template #default="{ row }">{{ row.firstHost }} ~ {{ row.lastHost }}</template>
            </el-table-column>
            <el-table-column prop="broadcastAddress" label="广播地址" min-width="140" class-name="mono" />
            <el-table-column prop="usableHosts" label="可用主机数" width="110" class-name="mono" />
          </el-table>
        </div>
      </el-tab-pane>

      <!-- Tab 2: 实验评分考核 -->
      <el-tab-pane label="子网计算实战考核" name="quiz">
        <div class="nl-card">
          <div class="nl-card-header">
            <span class="nl-card-title">实验任务 {{ challengeIdx + 1 }} / {{ challenges.length }}</span>
            <el-button
              size="small"
              @click="
                challengeIdx = (challengeIdx + 1) % challenges.length;
                challengeFeedback = null
              "
            >
              切换下一题
            </el-button>
          </div>
          <p class="challenge-prompt">{{ currentChallenge.prompt }}</p>
          <div class="quiz-form">
            <el-input v-model="ansNetwork" placeholder="网络号（如 192.168.20.64）" class="mono" />
            <el-input v-model="ansBroadcast" placeholder="广播地址（如 192.168.20.127）" class="mono" />
            <el-input-number v-model="ansHosts" :min="0" placeholder="可用主机数" />
            <el-button type="primary" @click="gradeChallenge">提交评分</el-button>
          </div>
          <el-alert
            v-if="challengeFeedback"
            style="margin-top: 14px"
            type="info"
            show-icon
            :closable="false"
            :title="challengeFeedback"
          />
        </div>
      </el-tab-pane>

      <!-- Tab 3: TCP 握手/挥手模拟 -->
      <el-tab-pane label="TCP 握手与挥手协议模拟" name="protocol">
        <div class="nl-card">
          <div class="nl-card-header">
            <el-radio-group v-model="protoMode" @change="protoStep = 0">
              <el-radio-button value="handshake">TCP 三次握手 (建立连接)</el-radio-button>
              <el-radio-button value="teardown">TCP 四次挥手 (断开连接)</el-radio-button>
            </el-radio-group>

            <div style="display: flex; gap: 8px">
              <el-button size="small" :disabled="protoStep <= 0" @click="protoStep--">上一步</el-button>
              <el-button
                size="small"
                type="primary"
                :disabled="protoStep >= activeProtoSteps.length - 1"
                @click="protoStep++"
              >
                下一步
              </el-button>
            </div>
          </div>

          <el-steps :active="protoStep" finish-status="success" align-center style="margin: 18px 0">
            <el-step
              v-for="(s, idx) in activeProtoSteps"
              :key="idx"
              :title="s.dir"
              :description="s.packet"
            />
          </el-steps>

          <div class="proto-stage">
            <div class="endpoint-card">
              <div class="ep-title">客户端 (Client)</div>
              <div class="ep-state mono">{{ activeProtoSteps[protoStep].clientState }}</div>
            </div>
            <div class="packet-card">
              <div class="pkt-dir">{{ activeProtoSteps[protoStep].dir }}</div>
              <div class="pkt-flags mono">{{ activeProtoSteps[protoStep].packet }}</div>
              <p class="pkt-note">{{ activeProtoSteps[protoStep].note }}</p>
            </div>
            <div class="endpoint-card">
              <div class="ep-title">服务端 (Server)</div>
              <div class="ep-state mono">{{ activeProtoSteps[protoStep].serverState }}</div>
            </div>
          </div>
        </div>
      </el-tab-pane>
    </el-tabs>
  </div>
</template>

<style scoped>
.calc-inputs {
  display: grid;
  grid-template-columns: 220px 1fr 220px;
  gap: 18px;
  align-items: end;
  margin-bottom: 16px;
}

.input-col label {
  display: block;
  font-size: 12px;
  color: var(--nl-text-secondary);
  margin-bottom: 6px;
}

.result-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 12px;
}

.res-box {
  padding: 12px;
  border-radius: 8px;
  background: var(--nl-bg-elevated);
  border: 1px solid var(--nl-border);
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.res-box span {
  font-size: 11.5px;
  color: var(--nl-text-muted);
}

.res-box strong {
  font-size: 14px;
}

.bit-panel {
  margin-top: 16px;
  padding: 14px;
  border-radius: 8px;
  background: var(--nl-bg-elevated);
  border: 1px solid var(--nl-border);
}

.bit-title {
  font-size: 12.5px;
  color: var(--nl-text-secondary);
  margin-bottom: 10px;
}

.bit-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 3px;
}

.bit-cell {
  width: 20px;
  height: 24px;
  border-radius: 4px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 12px;
  font-weight: 700;
}

.net-bit {
  background: rgba(56, 189, 248, 0.2);
  color: #38bdf8;
  border: 1px solid rgba(56, 189, 248, 0.4);
}

.host-bit {
  background: rgba(34, 197, 94, 0.16);
  color: #22c55e;
  border: 1px solid rgba(34, 197, 94, 0.35);
}

.bit-dot {
  font-weight: 800;
  margin: 0 3px;
  color: var(--nl-text-muted);
}

.bit-sub {
  margin-top: 10px;
  font-size: 12px;
  color: var(--nl-text-muted);
}

.challenge-prompt {
  font-size: 14px;
  margin-bottom: 14px;
}

.quiz-form {
  display: grid;
  grid-template-columns: 1fr 1fr 180px auto;
  gap: 10px;
}

.proto-stage {
  display: grid;
  grid-template-columns: 220px 1fr 220px;
  gap: 14px;
  align-items: stretch;
  margin-top: 16px;
}

.endpoint-card,
.packet-card {
  padding: 16px;
  border-radius: 10px;
  background: var(--nl-bg-elevated);
  border: 1px solid var(--nl-border);
  text-align: center;
}

.ep-title {
  font-size: 13px;
  color: var(--nl-text-secondary);
}

.ep-state {
  margin-top: 10px;
  font-size: 15px;
  font-weight: 700;
  color: var(--nl-accent);
}

.pkt-dir {
  font-size: 12.5px;
  font-weight: 700;
  color: var(--nl-success);
}

.pkt-flags {
  margin-top: 6px;
  font-size: 14px;
  font-weight: 700;
}

.pkt-note {
  margin: 10px 0 0;
  font-size: 13px;
  color: var(--nl-text-secondary);
  line-height: 1.55;
}

@media (max-width: 1180px) {
  .calc-inputs,
  .result-grid,
  .quiz-form,
  .proto-stage {
    grid-template-columns: 1fr;
  }
}
</style>
