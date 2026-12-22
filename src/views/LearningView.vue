<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Check, Edit, Right } from '@element-plus/icons-vue'
import { CURRICULUM_STAGES, type LessonItem } from '@/data/curriculum'
import { useLearningStore } from '@/stores/learning'
import { isTauriRuntime } from '@/api/tauri'

const router = useRouter()
const learningStore = useLearningStore()

const activeStageId = ref(CURRICULUM_STAGES[0].id)
const selectedLesson = ref<LessonItem>(CURRICULUM_STAGES[0].lessons[0])
const noteDraft = ref('')
const saving = ref(false)

const currentStage = computed(
  () => CURRICULUM_STAGES.find((s) => s.id === activeStageId.value) || CURRICULUM_STAGES[0]
)

const totalLessons = computed(() =>
  CURRICULUM_STAGES.reduce((acc, s) => acc + s.lessons.length, 0)
)

const overallPct = computed(() =>
  totalLessons.value > 0
    ? Math.round((learningStore.stats.completed_lessons / totalLessons.value) * 100)
    : 0
)

function selectLesson(stageId: string, lesson: LessonItem) {
  activeStageId.value = stageId
  selectedLesson.value = lesson
  noteDraft.value = learningStore.progressMap[lesson.id]?.notes || ''
}

function lessonStatus(lessonId: string): 'not_started' | 'in_progress' | 'completed' {
  return learningStore.progressMap[lessonId]?.status || 'not_started'
}

async function saveLessonState(status: 'not_started' | 'in_progress' | 'completed') {
  if (!isTauriRuntime()) {
    ElMessage.warning('浏览器预览模式下无法写入本地 SQLite 数据库')
    return
  }
  saving.value = true
  try {
    await learningStore.updateLesson(
      selectedLesson.value.id,
      activeStageId.value,
      status,
      noteDraft.value
    )
    ElMessage.success('学习进度与笔记已保存至 SQLite')
  } catch (err) {
    ElMessage.error(err instanceof Error ? err.message : String(err))
  } finally {
    saving.value = false
  }
}

onMounted(async () => {
  await learningStore.loadAll()
  noteDraft.value = learningStore.progressMap[selectedLesson.value.id]?.notes || ''
})
</script>

<template>
  <div class="nl-page">
    <div class="nl-page-header">
      <div>
        <h1 class="nl-page-title">网络学习中心</h1>
        <p class="nl-page-subtitle">
          从网络基础、核心协议、网络工程到 Windows 实战与网络安全，边学边练
        </p>
      </div>
      <div class="overall-box">
        <span class="overall-label">总完成度 {{ learningStore.stats.completed_lessons }} / {{ totalLessons }}</span>
        <el-progress :percentage="overallPct" style="width: 180px" />
      </div>
    </div>

    <div class="learn-grid">
      <!-- 左侧 5 阶段课程树 -->
      <div class="nl-card stage-tree">
        <div v-for="stage in CURRICULUM_STAGES" :key="stage.id" class="stage-block">
          <div class="stage-head" @click="activeStageId = stage.id">
            <div class="stage-title">{{ stage.stageTitle }}</div>
            <div class="stage-sub">{{ stage.subtitle }}</div>
          </div>
          <div class="lesson-list">
            <button
              v-for="lesson in stage.lessons"
              :key="lesson.id"
              class="lesson-btn"
              :class="{ active: selectedLesson.id === lesson.id }"
              @click="selectLesson(stage.id, lesson)"
            >
              <span class="lesson-name">{{ lesson.title }}</span>
              <el-tag
                size="small"
                :type="
                  lessonStatus(lesson.id) === 'completed'
                    ? 'success'
                    : lessonStatus(lesson.id) === 'in_progress'
                      ? 'warning'
                      : 'info'
                "
              >
                {{
                  lessonStatus(lesson.id) === 'completed'
                    ? '已完成'
                    : lessonStatus(lesson.id) === 'in_progress'
                      ? '学习中'
                      : `${lesson.durationMin}m`
                }}
              </el-tag>
            </button>
          </div>
        </div>
      </div>

      <!-- 右侧课时正文与实操联动 -->
      <div class="nl-card lesson-detail">
        <div class="nl-card-header">
          <div>
            <el-tag size="small" effect="plain">{{ currentStage.stageTitle }}</el-tag>
            <h2 class="lesson-h2">{{ selectedLesson.title }}</h2>
          </div>
          <div class="status-actions">
            <el-button
              size="small"
              :loading="saving"
              @click="saveLessonState('in_progress')"
            >
              标记学习中
            </el-button>
            <el-button
              size="small"
              type="success"
              :icon="Check"
              :loading="saving"
              @click="saveLessonState('completed')"
            >
              标记已完成
            </el-button>
          </div>
        </div>

        <p class="lesson-summary">{{ selectedLesson.summary }}</p>

        <div class="section-box">
          <h3>核心知识点</h3>
          <ul>
            <li v-for="(pt, idx) in selectedLesson.keyPoints" :key="idx">{{ pt }}</li>
          </ul>
        </div>

        <div class="practice-box">
          <div class="practice-title">Windows 真实环境实战任务</div>
          <p>{{ selectedLesson.practiceTip }}</p>
          <el-button
            v-if="selectedLesson.relatedRoute"
            type="primary"
            size="small"
            @click="router.push(selectedLesson.relatedRoute)"
          >
            前往对应工具实操 <el-icon style="margin-left: 4px"><Right /></el-icon>
          </el-button>
        </div>

        <div class="notes-box">
          <div class="notes-head">
            <span><el-icon><Edit /></el-icon> 个人学习笔记（本地 SQLite 持久化）</span>
            <el-button
              size="small"
              type="primary"
              plain
              :loading="saving"
              @click="saveLessonState(lessonStatus(selectedLesson.id))"
            >
              保存笔记
            </el-button>
          </div>
          <el-input
            v-model="noteDraft"
            type="textarea"
            :rows="5"
            placeholder="记录你的命令实操观察结果、重点概念或疑难点..."
          />
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.overall-box {
  display: flex;
  align-items: center;
  gap: 12px;
}

.overall-label {
  font-size: 12.5px;
  color: var(--nl-text-secondary);
}

.learn-grid {
  display: grid;
  grid-template-columns: 340px 1fr;
  gap: 14px;
  align-items: start;
}

.stage-tree {
  display: flex;
  flex-direction: column;
  gap: 14px;
  max-height: calc(100vh - 150px);
  overflow-y: auto;
}

.stage-head {
  cursor: pointer;
  margin-bottom: 6px;
}

.stage-title {
  font-size: 13.5px;
  font-weight: 700;
  color: var(--nl-accent);
}

.stage-sub {
  font-size: 11.5px;
  color: var(--nl-text-muted);
  margin-top: 2px;
}

.lesson-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.lesson-btn {
  border: 1px solid transparent;
  background: var(--nl-bg-elevated);
  color: var(--nl-text-secondary);
  padding: 8px 10px;
  border-radius: 8px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  text-align: left;
  font-size: 12.5px;
}

.lesson-btn:hover {
  color: var(--nl-text-primary);
  border-color: var(--nl-border-strong);
}

.lesson-btn.active {
  background: var(--nl-accent-soft);
  border-color: rgba(56, 189, 248, 0.4);
  color: var(--nl-text-primary);
  font-weight: 600;
}

.lesson-h2 {
  margin: 8px 0 0;
  font-size: 19px;
}

.status-actions {
  display: flex;
  gap: 8px;
}

.lesson-summary {
  font-size: 14px;
  line-height: 1.65;
  color: var(--nl-text-secondary);
}

.section-box h3 {
  font-size: 14px;
  margin: 14px 0 8px;
}

.section-box ul {
  margin: 0;
  padding-left: 18px;
  line-height: 1.75;
  font-size: 13.5px;
}

.practice-box {
  margin-top: 16px;
  padding: 14px;
  border-radius: 9px;
  background: var(--nl-accent-soft);
  border: 1px solid rgba(56, 189, 248, 0.3);
}

.practice-title {
  font-size: 13px;
  font-weight: 700;
  color: var(--nl-accent);
}

.practice-box p {
  margin: 6px 0 10px;
  font-size: 13px;
}

.notes-box {
  margin-top: 18px;
}

.notes-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 8px;
  font-size: 13px;
  font-weight: 600;
}

@media (max-width: 1180px) {
  .learn-grid {
    grid-template-columns: 1fr;
  }
}
</style>
