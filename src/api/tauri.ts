import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'

export interface TauriInvokeError {
  code?: string
  message?: string
}

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

export async function invokeSafe<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauriRuntime()) {
    throw new Error('当前处于浏览器静态预览模式，请使用 Tauri Windows 桌面端运行以访问本机系统 API 与 SQLite。')
  }
  try {
    return await invoke<T>(command, args)
  } catch (err: unknown) {
    if (typeof err === 'object' && err !== null && 'message' in err) {
      const typed = err as TauriInvokeError
      const errObj = new Error(typed.message || '系统调用失败') as Error & { code?: string }
      errObj.code = typed.code
      throw errObj
    }
    throw new Error(String(err))
  }
}

export async function listenSafe<T>(
  event: string,
  handler: (payload: T) => void
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {}
  }
  return listen<T>(event, (ev) => handler(ev.payload))
}
