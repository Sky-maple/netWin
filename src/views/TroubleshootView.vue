<script setup lang="ts">
import { computed, ref } from 'vue'
import { ElMessage } from 'element-plus'
import { VideoPlay, CircleCheck } from '@element-plus/icons-vue'
import TerminalOutput from '@/components/common/TerminalOutput.vue'
import { TROUBLESHOOT_CASES, type TroubleshootStep } from '@/data/troubleshooting'
import { useDiagnosticsStore } from '@/stores/diagnostics'
import { useLearningStore } from '@/stores/learning'
import { isTauriRuntime } from '@/api/tauri'

const diagStore = useDiagnosticsStore()
const learningStore = useLearningStore()

const selectedCaseId = ref(TROUBLESHOOT_CASES[0].id)
const completedSteps = ref<Record<string, boolean>>({})

const activeCase = computed(
  () => TROUBLESHOOT_CASES.find((c) => c.id === selectedCaseId.value) || TROUBLESHOOT_CASES[0]
)

async function runCaseStep(stepIdx: number, step: TroubleshootStep) {
  await diagStore.execute(step.presetRequest)
  completedSteps.value[`${activeCase.value.id}:${stepIdx}`] = true
}

async function finishCase() {
  const total = activeCase.value.steps.length
  const done = activeCase.value.steps.filter(
    (_, idx) => completedSteps.value[`${activeCase.value.id}:${idx}`]
  ).length
  const score = Math.round((done / total) * 100)
  if (isTauriRuntime()) {
    await learningStore.saveLabScore(activeCase.value.id, 'troubleshoot', score, {
      done,
      total,
    })
    ElMessage.success(`排障案例已完成 (${score} 分)，已保存至 SQLite`)
  } else {
    ElMessage.info(`已完成 ${done}/${total} 步（${score} 分）`)
  }
}
</script>

<template>
  <div class="nl-page">
    <div class="nl-page-header">
      <div>
        <h1 class="nl-page-title">企业网络故障排查中心</h1>
        <p class="nl-page-subtitle">
          8 大真实企业排障剧本，按步骤在本机直接运行诊断命令并结合预期输出定位根因
        </p>
      </div>
    </div>

    <div class="ts-layout">
      <!-- 左侧案例列表 -->
      <div class="nl-card ts-rail">
        <button
          v-for="item in TROUBLESHOOT_CASES"
          :key="item.id"
          class="ts-btn"
          :class="{ active: item.id === selectedCaseId }"
          @click="selectedCaseId = item.id"
        >
          <div class="ts-title">{{ item.title }}</div>
          <el-tag size="small" effect="plain">{{ item.severity }}</el-tag>
        </button>
      </div>

      <!-- 右侧排障剧本与内嵌实时终端 -->
      <div class="ts-main">
        <div class="nl-card">
          <div class="nl-card-header">
            <div>
              <h2 class="case-h2">{{ activeCase.title }}</h2>
              <p class="case-symptom"><strong>故障现象：</strong>{{ activeCase.symptom }}</p>
              <p class="case-cause"><strong>常见根因：</strong>{{ activeCase.rootCauseSummary }}</p>
            </div>
            <el-button type="success" :icon="CircleCheck" @click="finishCase">
              完成案例并评分
            </el-button>
          </div>

          <div class="steps-list">
            <div v-for="(step, idx) in activeCase.steps" :key="idx" class="step-card">
              <div class="step-head">
                <span class="step-title">{{ step.stepTitle }}</span>
                <div style="display: flex; align-items: center; gap: 8px">
                  <el-tag
                    v-if="completedSteps[`${activeCase.id}:${idx}`]"
                    type="success"
                    size="small"
                  >
                    已执行
                  </el-tag>
                  <el-button
                    type="primary"
                    size="small"
                    :icon="VideoPlay"
                    :loading="diagStore.running"
                    @click="runCaseStep(idx, step)"
                  >
                    执行本步命令
                  </el-button>
                </div>
              </div>
              <p class="step-inst">{{ step.instruction }}</p>
              <div class="step-hints">
                <div><strong>预期观察：</strong>{{ step.expectedObservation }}</div>
                <div><strong>判断依据：</strong>{{ step.conclusionHint }}</div>
              </div>
            </div>
          </div>
        </div>

        <TerminalOutput
          :lines="diagStore.liveLines"
          :running="diagStore.running"
          :command-line="diagStore.lastResult?.command_line || '点击上方任意步骤“执行本步命令”查看真实反馈'"
        />
      </div>
    </div>
  </div>
</template>

<style scoped>
.ts-layout {
  display: grid;
  grid-template-columns: 290px 1fr;
  gap: 14px;
  align-items: start;
}

.ts-rail {
  padding: 10px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.ts-btn {
  border: 1px solid transparent;
  background: var(--nl-bg-elevated);
  color: var(--nl-text-secondary);
  padding: 10px;
  border-radius: 8px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  text-align: left;
  font-size: 12.5px;
}

.ts-btn.active {
  background: var(--nl-accent-soft);
  border-color: rgba(56, 189, 248, 0.4);
  color: var(--nl-text-primary);
  font-weight: 600;
}

.ts-main {
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-width: 0;
}

.case-h2 {
  margin: 0 0 6px;
  font-size: 18px;
}

.case-symptom,
.case-cause {
  margin: 4px 0;
  font-size: 13px;
  color: var(--nl-text-secondary);
}

.steps-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-top: 12px;
}

.step-card {
  padding: 12px 14px;
  border-radius: 9px;
  background: var(--nl-bg-elevated);
  border: 1px solid var(--nl-border);
}

.step-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 10px;
}

.step-title {
  font-size: 14px;
  font-weight: 700;
  color: var(--nl-accent);
}

.step-inst {
  margin: 8px 0;
  font-size: 13px;
}

.step-hints {
  font-size: 12.5px;
  color: var(--nl-text-secondary);
  display: flex;
  flex-direction: column;
  gap: 4px;
}

@media (max-width: 1180px) {
  .ts-layout {
    grid-template-columns: 1fr;
  }
}
</style>
