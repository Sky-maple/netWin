<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import * as monaco from 'monaco-editor'
import editorWorker from 'monaco-editor/esm/vs/editor/editor.worker?worker'
import { useAppStore } from '@/stores/app'

const props = withDefaults(
  defineProps<{
    modelValue: string
    language?: string
    readOnly?: boolean
    height?: string
  }>(),
  {
    language: 'shell',
    readOnly: true,
    height: '88px',
  }
)

const emit = defineEmits<{
  (e: 'update:modelValue', value: string): void
}>()

const containerRef = ref<HTMLElement | null>(null)
const appStore = useAppStore()
let editor: monaco.editor.IStandaloneCodeEditor | null = null

if (typeof self !== 'undefined' && !(self as unknown as Record<string, unknown>).MonacoEnvironment) {
  ;(self as unknown as Record<string, unknown>).MonacoEnvironment = {
    getWorker() {
      return new editorWorker()
    },
  }
}

onMounted(() => {
  if (!containerRef.value) return
  editor = monaco.editor.create(containerRef.value, {
    value: props.modelValue,
    language: props.language,
    theme: appStore.theme === 'dark' ? 'vs-dark' : 'vs',
    readOnly: props.readOnly,
    minimap: { enabled: false },
    lineNumbers: 'off',
    glyphMargin: false,
    folding: false,
    scrollBeyondLastLine: false,
    wordWrap: 'on',
    fontSize: 13,
    fontFamily: "'Cascadia Code', 'JetBrains Mono', Consolas, monospace",
    automaticLayout: true,
    padding: { top: 10, bottom: 10 },
  })

  editor.onDidChangeModelContent(() => {
    if (!editor || props.readOnly) return
    emit('update:modelValue', editor.getValue())
  })
})

watch(
  () => props.modelValue,
  (val) => {
    if (editor && editor.getValue() !== val) {
      editor.setValue(val)
    }
  }
)

watch(
  () => appStore.theme,
  (t) => {
    monaco.editor.setTheme(t === 'dark' ? 'vs-dark' : 'vs')
  }
)

onBeforeUnmount(() => {
  editor?.dispose()
})
</script>

<template>
  <div ref="containerRef" class="monaco-box" :style="{ height }"></div>
</template>

<style scoped>
.monaco-box {
  width: 100%;
  border-radius: 8px;
  overflow: hidden;
  border: 1px solid var(--nl-border);
}
</style>
