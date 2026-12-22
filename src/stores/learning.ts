import { defineStore } from 'pinia'
import { ref } from 'vue'
import { learningApi } from '@/api/learning'
import { isTauriRuntime } from '@/api/tauri'
import type {
  CommandMasteryRow,
  LabRecordRow,
  LearningProgressRow,
  LearningStats,
} from '@/types/learning'

export const useLearningStore = defineStore('learning', () => {
  const progressMap = ref<Record<string, LearningProgressRow>>({})
  const masteryMap = ref<Record<string, CommandMasteryRow>>({})
  const labRecords = ref<LabRecordRow[]>([])
  const stats = ref<LearningStats>({
    completed_lessons: 0,
    in_progress_lessons: 0,
    practiced_commands: 0,
    completed_labs: 0,
    total_diagnostics_run: 0,
  })

  async function loadAll() {
    if (!isTauriRuntime()) return
    try {
      const [progressList, masteryList, labs, st] = await Promise.all([
        learningApi.listProgress(),
        learningApi.listMastery(),
        learningApi.listLabRecords(50),
        learningApi.getStats(),
      ])
      const pMap: Record<string, LearningProgressRow> = {}
      for (const row of progressList) pMap[row.lesson_id] = row
      progressMap.value = pMap

      const mMap: Record<string, CommandMasteryRow> = {}
      for (const row of masteryList) mMap[row.command_id] = row
      masteryMap.value = mMap

      labRecords.value = labs
      stats.value = st
    } catch {
      // ignore if not ready
    }
  }

  async function updateLesson(
    lessonId: string,
    moduleId: string,
    status: 'not_started' | 'in_progress' | 'completed',
    notes: string
  ) {
    const row = await learningApi.saveProgress(lessonId, moduleId, status, notes)
    progressMap.value[lessonId] = row
    await refreshStats()
  }

  async function saveCommandScore(commandId: string, score: number) {
    const row = await learningApi.recordMastery(commandId, score)
    masteryMap.value[commandId] = row
    await refreshStats()
  }

  async function saveLabScore(labId: string, labType: string, score: number, summary: unknown) {
    const row = await learningApi.saveLabRecord(
      labId,
      labType,
      score,
      JSON.stringify(summary)
    )
    labRecords.value.unshift(row)
    await refreshStats()
  }

  async function refreshStats() {
    if (!isTauriRuntime()) return
    try {
      stats.value = await learningApi.getStats()
    } catch {
      // ignore
    }
  }

  return {
    progressMap,
    masteryMap,
    labRecords,
    stats,
    loadAll,
    updateLesson,
    saveCommandScore,
    saveLabScore,
    refreshStats,
  }
})
