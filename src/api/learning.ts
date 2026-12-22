import { invokeSafe } from './tauri'
import type {
  CommandMasteryRow,
  LabRecordRow,
  LearningProgressRow,
  LearningStats,
} from '@/types/learning'

export const learningApi = {
  saveProgress: (lessonId: string, moduleId: string, status: string, notes: string) =>
    invokeSafe<LearningProgressRow>('save_learning_progress', {
      lessonId,
      moduleId,
      status,
      notes,
    }),

  listProgress: () => invokeSafe<LearningProgressRow[]>('list_learning_progress'),

  recordMastery: (commandId: string, score: number) =>
    invokeSafe<CommandMasteryRow>('record_command_mastery', { commandId, score }),

  listMastery: () => invokeSafe<CommandMasteryRow[]>('list_command_mastery'),

  saveLabRecord: (labId: string, labType: string, score: number, summaryJson: string) =>
    invokeSafe<LabRecordRow>('save_lab_record', {
      labId,
      labType,
      score,
      summaryJson,
    }),

  listLabRecords: (limit = 50) => invokeSafe<LabRecordRow[]>('list_lab_records', { limit }),

  getStats: () => invokeSafe<LearningStats>('get_learning_stats'),

  getPreference: (key: string) => invokeSafe<string | null>('get_preference', { key }),

  setPreference: (key: string, value: string) =>
    invokeSafe<void>('set_preference', { key, value }),
}
