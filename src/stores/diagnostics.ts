import { defineStore } from 'pinia'
import { ref } from 'vue'
import { diagnosticsApi } from '@/api/diagnostics'
import type {
  CommandExecutionResult,
  CommandHistoryRow,
  DiagnosticRequest,
  DiagnosticToolId,
  StreamChunkEvent,
} from '@/types/diagnostics'

export interface TerminalLine {
  stream: 'stdout' | 'stderr' | 'meta'
  text: string
}

export const useDiagnosticsStore = defineStore('diagnostics', () => {
  const activeTool = ref<DiagnosticToolId>('ping')
  const pendingPreset = ref<DiagnosticRequest | null>(null)
  const running = ref(false)
  const currentExecutionId = ref<string | null>(null)
  const liveLines = ref<TerminalLine[]>([])
  const lastResult = ref<CommandExecutionResult | null>(null)
  const history = ref<CommandHistoryRow[]>([])
  const errorMsg = ref<string | null>(null)

  let unlistenFn: (() => void) | null = null

  async function ensureStreamListener() {
    if (unlistenFn) return
    unlistenFn = await diagnosticsApi.onStream((ev: StreamChunkEvent) => {
      if (currentExecutionId.value && ev.execution_id !== currentExecutionId.value) return
      const chunks = ev.text.split(/\r?\n/)
      for (let i = 0; i < chunks.length; i++) {
        const line = chunks[i]
        if (i === chunks.length - 1 && line === '') continue
        liveLines.value.push({ stream: ev.stream, text: line })
      }
      if (liveLines.value.length > 4000) {
        liveLines.value.splice(0, liveLines.value.length - 4000)
      }
    })
  }

  function queuePreset(req: DiagnosticRequest) {
    activeTool.value = req.tool
    pendingPreset.value = req
  }

  async function execute(req: DiagnosticRequest): Promise<CommandExecutionResult | null> {
    await ensureStreamListener()
    const execId = crypto.randomUUID()
    currentExecutionId.value = execId
    running.value = true
    errorMsg.value = null
    liveLines.value = []
    lastResult.value = null

    try {
      const res = await diagnosticsApi.run(req, execId)
      lastResult.value = res
      await refreshHistory()
      return res
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err)
      errorMsg.value = msg
      liveLines.value.push({ stream: 'stderr', text: msg })
      return null
    } finally {
      running.value = false
      currentExecutionId.value = null
    }
  }

  async function cancelCurrent() {
    if (!currentExecutionId.value) return
    try {
      await diagnosticsApi.cancel(currentExecutionId.value)
    } catch {
      // ignore
    }
  }

  async function refreshHistory(toolFilter?: string) {
    try {
      history.value = await diagnosticsApi.listHistory(50, toolFilter)
    } catch {
      // ignore in browser preview
    }
  }

  async function clearAllHistory() {
    await diagnosticsApi.clearHistory()
    history.value = []
  }

  return {
    activeTool,
    pendingPreset,
    running,
    liveLines,
    lastResult,
    history,
    errorMsg,
    queuePreset,
    execute,
    cancelCurrent,
    refreshHistory,
    clearAllHistory,
  }
})
