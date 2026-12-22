<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { VideoPlay, Trophy } from '@element-plus/icons-vue'
import MonacoCommandBox from '@/components/common/MonacoCommandBox.vue'
import { COMMAND_GUIDES, type CommandGuide } from '@/data/commands'
import { useDiagnosticsStore } from '@/stores/diagnostics'
import { useLearningStore } from '@/stores/learning'
import { isTauriRuntime } from '@/api/tauri'

const router = useRouter()
const diagStore = useDiagnosticsStore()
const learningStore = useLearningStore()

const selectedId = ref(COMMAND_GUIDES[0].id)
const selectedQuizAnswers = ref<Record<number, number>>({})
const quizSubmitted = ref(false)

const currentGuide = computed<CommandGuide>(
  () => COMMAND_GUIDES.find((c) => c.id === selectedId.value) || COMMAND_GUIDES[0]
)

function selectCommand(id: CommandGuide['id']) {
  selectedId.value = id
  selectedQuizAnswers.value = {}
  quizSubmitted.value = false
}

function jumpAndExecute() {
  diagStore.queuePreset(currentGuide.value.quickPreset)
  router.push('/diagnostics')
}

async function submitQuiz() {
  const qs = currentGuide.value.quiz
  if (qs.length === 0) return
  let correct = 0
  qs.forEach((q, idx) => {
    if (selectedQuizAnswers.value[idx] === q.answerIndex) correct++
  })
  const score = Math.round((correct / qs.length) * 100)
  quizSubmitted.value = true

  if (isTauriRuntime()) {
    try {
      await learningStore.saveCommandScore(currentGuide.value.id, score)
      ElMessage.success(`考核得分 ${score} 分，已记录到 SQLite`)
    } catch {
      // ignore
    }
  } else {
    ElMessage.info(`预览模式得分：${score} 分`)
  }
}

onMounted(() => {
  learningStore.loadAll()
})
</script>

<template>
  <div class="nl-page">
    <div class="nl-page-header">
      <div>
        <h1 class="nl-page-title">命令学习中心</h1>
        <p class="nl-page-subtitle">
          全面覆盖 Windows 原生网络指令场景、语法、参数解释、常见报错分析与闯关考核
        </p>
      </div>
    </div>

    <div class="cmd-layout">
      <!-- 左侧命令目录 -->
      <div class="nl-card cmd-rail">
        <button
          v-for="item in COMMAND_GUIDES"
          :key="item.id"
          class="cmd-btn"
          :class="{ active: item.id === selectedId }"
          @click="selectCommand(item.id)"
        >
          <div>
            <div class="mono cmd-name">{{ item.name }}</div>
            <div class="cmd-cat">{{ item.category }}</div>
          </div>
          <el-tag
            v-if="learningStore.masteryMap[item.id]"
            size="small"
            :type="learningStore.masteryMap[item.id].best_score >= 80 ? 'success' : 'warning'"
          >
            {{ learningStore.masteryMap[item.id].best_score }}分
          </el-tag>
        </button>
      </div>

      <!-- 右侧命令详情与闯关 -->
      <div class="cmd-main">
        <div class="nl-card">
          <div class="nl-card-header">
            <div>
              <span class="mono cmd-title">{{ currentGuide.name }}</span>
              <p class="cmd-summary">{{ currentGuide.summary }}</p>
            </div>
            <el-button type="primary" :icon="VideoPlay" @click="jumpAndExecute">
              带入诊断中心运行
            </el-button>
          </div>

          <div class="sub-block">
            <h4>标准语法</h4>
            <MonacoCommandBox :model-value="currentGuide.syntax" height="54px" />
          </div>

          <div class="two-col">
            <div class="sub-block">
              <h4>典型使用场景</h4>
              <ul>
                <li v-for="(s, idx) in currentGuide.scenarios" :key="idx">{{ s }}</li>
              </ul>
            </div>
            <div class="sub-block">
              <h4>输出重点字段解读</h4>
              <ul>
                <li v-for="(o, idx) in currentGuide.outputGuide" :key="idx">{{ o }}</li>
              </ul>
            </div>
          </div>

          <div class="sub-block">
            <h4>核心参数解析</h4>
            <el-table :data="currentGuide.params" size="small" border>
              <el-table-column prop="flag" label="参数" width="180" class-name="mono" />
              <el-table-column prop="description" label="作用说明" />
            </el-table>
          </div>

          <div class="sub-block">
            <h4>实用示例</h4>
            <div v-for="(ex, idx) in currentGuide.examples" :key="idx" class="example-row">
              <code class="mono">{{ ex.cmd }}</code>
              <span>{{ ex.note }}</span>
            </div>
          </div>

          <div v-if="currentGuide.commonErrors.length" class="sub-block">
            <h4>常见报错与排查</h4>
            <div v-for="(err, idx) in currentGuide.commonErrors" :key="idx" class="err-row">
              <strong>{{ err.error }}：</strong>
              <span>{{ err.cause }}</span>
            </div>
          </div>
        </div>

        <!-- 闯关考核 -->
        <div class="nl-card">
          <div class="nl-card-header">
            <span class="nl-card-title">
              <el-icon><Trophy /></el-icon>
              命令闯关考核
            </span>
            <el-button type="success" size="small" @click="submitQuiz">提交批改</el-button>
          </div>

          <div v-for="(q, qIdx) in currentGuide.quiz" :key="qIdx" class="quiz-item">
            <div class="q-title">{{ qIdx + 1 }}. {{ q.question }}</div>
            <el-radio-group v-model="selectedQuizAnswers[qIdx]" class="q-options">
              <el-radio v-for="(opt, oIdx) in q.options" :key="oIdx" :value="oIdx">
                {{ opt }}
              </el-radio>
            </el-radio-group>
            <div
              v-if="quizSubmitted"
              class="q-explain"
              :class="selectedQuizAnswers[qIdx] === q.answerIndex ? 'ok' : 'bad'"
            >
              {{ selectedQuizAnswers[qIdx] === q.answerIndex ? '回答正确：' : '回答有误：' }}
              {{ q.explanation }}
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.cmd-layout {
  display: grid;
  grid-template-columns: 235px 1fr;
  gap: 14px;
  align-items: start;
}

.cmd-rail {
  padding: 10px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.cmd-btn {
  border: 1px solid transparent;
  background: transparent;
  color: var(--nl-text-secondary);
  padding: 8px 10px;
  border-radius: 8px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: space-between;
  text-align: left;
}

.cmd-btn:hover {
  background: var(--nl-bg-elevated);
  color: var(--nl-text-primary);
}

.cmd-btn.active {
  background: var(--nl-accent-soft);
  border-color: rgba(56, 189, 248, 0.35);
  color: var(--nl-accent);
}

.cmd-name {
  font-size: 13px;
  font-weight: 600;
}

.cmd-cat {
  font-size: 11px;
  color: var(--nl-text-muted);
}

.cmd-main {
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-width: 0;
}

.cmd-title {
  font-size: 20px;
  font-weight: 700;
}

.cmd-summary {
  margin: 6px 0 0;
  font-size: 13.5px;
  color: var(--nl-text-secondary);
}

.sub-block {
  margin-top: 14px;
}

.sub-block h4 {
  margin: 0 0 8px;
  font-size: 13.5px;
}

.sub-block ul {
  margin: 0;
  padding-left: 18px;
  font-size: 13px;
  line-height: 1.7;
}

.two-col {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
}

.example-row,
.err-row {
  padding: 8px 10px;
  border-radius: 8px;
  background: var(--nl-bg-elevated);
  border: 1px solid var(--nl-border);
  margin-bottom: 6px;
  font-size: 12.5px;
  display: flex;
  gap: 12px;
  flex-wrap: wrap;
}

.example-row code {
  color: var(--nl-accent);
  font-weight: 600;
}

.quiz-item {
  padding: 12px 0;
  border-bottom: 1px solid var(--nl-border);
}

.quiz-item:last-child {
  border-bottom: none;
}

.q-title {
  font-size: 13.5px;
  font-weight: 600;
  margin-bottom: 8px;
}

.q-options {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 6px;
}

.q-explain {
  margin-top: 8px;
  font-size: 12.5px;
  padding: 8px 10px;
  border-radius: 6px;
}

.q-explain.ok {
  background: rgba(34, 197, 94, 0.12);
  color: var(--nl-success);
}

.q-explain.bad {
  background: rgba(239, 68, 68, 0.12);
  color: var(--nl-danger);
}

@media (max-width: 1180px) {
  .cmd-layout,
  .two-col {
    grid-template-columns: 1fr;
  }
}
</style>
