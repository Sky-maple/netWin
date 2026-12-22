<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { CopyDocument } from '@element-plus/icons-vue'
import { ElMessage } from 'element-plus'
import type { TerminalLine } from '@/stores/diagnostics'

const props = defineProps<{
  lines: TerminalLine[]
  running?: boolean
  commandLine?: string
}>()

const bodyRef = ref<HTMLElement | null>(null)

watch(
  () => props.lines.length,
  async () => {
    await nextTick()
    if (bodyRef.value) {
      bodyRef.value.scrollTop = bodyRef.value.scrollHeight
    }
  }
)

async function copyAll() {
  const text = props.lines.map((l) => l.text).join('\n')
  if (!text) return
  try {
    await navigator.clipboard.writeText(text)
    ElMessage.success('已复制终端输出到剪贴板')
  } catch {
    ElMessage.warning('复制失败，请手动选中复制')
  }
}
</script>

<template>
  <div class="terminal-wrap">
    <div class="terminal-head">
      <div class="terminal-dots">
        <span class="dot red"></span>
        <span class="dot yellow"></span>
        <span class="dot green"></span>
        <span class="terminal-title mono">{{ commandLine || 'Windows受控诊断终端 (stdout / stderr 分离)' }}</span>
      </div>
      <div class="terminal-actions">
        <span v-if="running" class="running-indicator">执行中...</span>
        <el-button size="small" text :icon="CopyDocument" @click="copyAll">复制输出</el-button>
      </div>
    </div>
    <div ref="bodyRef" class="terminal-body mono">
      <div v-if="lines.length === 0" class="terminal-empty">
        点击“立即执行”后，Windows 原生命令标准输出与错误输出将实时显示在此处。
      </div>
      <div
        v-for="(line, idx) in lines"
        :key="idx"
        class="terminal-line"
        :class="`stream-${line.stream}`"
      >
        {{ line.text }}
      </div>
    </div>
  </div>
</template>

<style scoped>
.terminal-wrap {
  border-radius: 10px;
  border: 1px solid #1e293b;
  background: var(--nl-bg-terminal);
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.terminal-head {
  height: 36px;
  padding: 0 12px;
  background: #0f172a;
  border-bottom: 1px solid #1e293b;
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.terminal-dots {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}

.dot {
  width: 9px;
  height: 9px;
  border-radius: 50%;
}
.dot.red {
  background: #ef4444;
}
.dot.yellow {
  background: #f59e0b;
}
.dot.green {
  background: #22c55e;
}

.terminal-title {
  margin-left: 8px;
  font-size: 12px;
  color: #94a3b8;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.terminal-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.running-indicator {
  font-size: 12px;
  color: #38bdf8;
}

.terminal-body {
  padding: 12px 14px;
  min-height: 240px;
  max-height: 380px;
  overflow-y: auto;
  font-size: 12.5px;
  line-height: 1.55;
  color: #e2e8f0;
  white-space: pre-wrap;
  word-break: break-all;
}

.terminal-empty {
  color: #64748b;
  font-family: var(--font-sans);
}

.stream-meta {
  color: #38bdf8;
  font-weight: 600;
  margin-bottom: 4px;
}

.stream-stdout {
  color: #e2e8f0;
}

.stream-stderr {
  color: #f87171;
}
</style>
