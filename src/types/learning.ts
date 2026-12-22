export interface LearningProgressRow {
  lesson_id: string
  module_id: string
  status: 'not_started' | 'in_progress' | 'completed'
  notes: string
  updated_at: string
}

export interface CommandMasteryRow {
  command_id: string
  attempts: number
  best_score: number
  last_practiced_at: string
}

export interface LabRecordRow {
  id: number
  lab_id: string
  lab_type: string
  score: number
  summary_json: string
  completed_at: string
}

export interface LearningStats {
  completed_lessons: number
  in_progress_lessons: number
  practiced_commands: number
  completed_labs: number
  total_diagnostics_run: number
}
