import { invokeSafe, listenSafe } from './tauri'
import type {
  CommandExecutionResult,
  CommandHistoryRow,
  DiagnosticRequest,
  StreamChunkEvent,
} from '@/types/diagnostics'

export const diagnosticsApi = {
  run: (request: DiagnosticRequest, executionId?: string) =>
    invokeSafe<CommandExecutionResult>('run_diagnostic_command', {
      request,
      executionId: executionId ?? null,
    }),

  cancel: (executionId: string) =>
    invokeSafe<boolean>('cancel_diagnostic_command', { executionId }),

  listHistory: (limit = 50, toolFilter?: string) =>
    invokeSafe<CommandHistoryRow[]>('list_command_history', {
      limit,
      toolFilter: toolFilter ?? null,
    }),

  clearHistory: () => invokeSafe<void>('clear_command_history'),

  onStream: (handler: (ev: StreamChunkEvent) => void) =>
    listenSafe<StreamChunkEvent>('diag://stream', handler),
}
