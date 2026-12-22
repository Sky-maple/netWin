<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import * as echarts from 'echarts'
import { useAppStore } from '@/stores/app'
import { formatBytesRate } from '@/utils/format'

export interface TrafficPoint {
  time: string
  rxRate: number
  txRate: number
}

const props = defineProps<{
  points: TrafficPoint[]
}>()

const chartRef = ref<HTMLElement | null>(null)
const appStore = useAppStore()
let chart: echarts.ECharts | null = null

function renderChart() {
  if (!chart) return
  const isDark = appStore.theme === 'dark'
  const textColor = isDark ? '#94a3b8' : '#475569'
  const splitLineColor = isDark ? '#1e293b' : '#e2e8f0'

  chart.setOption({
    backgroundColor: 'transparent',
    tooltip: {
      trigger: 'axis',
      formatter(params: unknown) {
        const list = Array.isArray(params) ? params : []
        if (!list.length) return ''
        const title = (list[0] as { axisValue: string }).axisValue
        const lines = list.map((item: { marker: string; seriesName: string; value: number }) => {
          return `${item.marker} ${item.seriesName}: <b>${formatBytesRate(item.value)}</b>`
        })
        return `${title}<br/>${lines.join('<br/>')}`
      },
    },
    legend: {
      data: ['下载 (RX)', '上传 (TX)'],
      right: 8,
      top: 0,
      textStyle: { color: textColor, fontSize: 12 },
    },
    grid: { left: 62, right: 16, top: 30, bottom: 24 },
    xAxis: {
      type: 'category',
      boundaryGap: false,
      data: props.points.map((p) => p.time),
      axisLabel: { color: textColor, fontSize: 11 },
      axisLine: { lineStyle: { color: splitLineColor } },
    },
    yAxis: {
      type: 'value',
      axisLabel: {
        color: textColor,
        fontSize: 11,
        formatter: (v: number) => formatBytesRate(v),
      },
      splitLine: { lineStyle: { color: splitLineColor } },
    },
    series: [
      {
        name: '下载 (RX)',
        type: 'line',
        smooth: true,
        showSymbol: false,
        data: props.points.map((p) => p.rxRate),
        lineStyle: { width: 2, color: '#38bdf8' },
        areaStyle: { color: 'rgba(56, 189, 248, 0.16)' },
      },
      {
        name: '上传 (TX)',
        type: 'line',
        smooth: true,
        showSymbol: false,
        data: props.points.map((p) => p.txRate),
        lineStyle: { width: 2, color: '#22c55e' },
        areaStyle: { color: 'rgba(34, 197, 94, 0.12)' },
      },
    ],
  })
}

function handleResize() {
  chart?.resize()
}

onMounted(() => {
  if (!chartRef.value) return
  chart = echarts.init(chartRef.value)
  renderChart()
  window.addEventListener('resize', handleResize)
})

watch(() => [props.points.length, appStore.theme], renderChart, { deep: true })

onBeforeUnmount(() => {
  window.removeEventListener('resize', handleResize)
  chart?.dispose()
})
</script>

<template>
  <div ref="chartRef" class="traffic-chart"></div>
</template>

<style scoped>
.traffic-chart {
  width: 100%;
  height: 230px;
}
</style>
