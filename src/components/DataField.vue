<template>
  <div class="data-field" :class="{ multiline }">
    <div class="field-label">{{ label }}</div>
    <div class="field-content">
      <template v-if="!value">
        <span class="field-empty">-</span>
      </template>
      <template v-else-if="link">
        <a :href="value" target="_blank" class="field-link selectable">{{ value }}</a>
      </template>
      <template v-else-if="secret && !showSecret">
        <span class="field-secret">{{ maskedValue }}</span>
        <el-button text size="small" @click="showSecret = true">
          <el-icon><View /></el-icon>
        </el-button>
      </template>
      <template v-else>
        <span class="field-value selectable" :class="{ multiline }">{{ value }}</span>
        <el-button v-if="secret" text size="small" @click="showSecret = false">
          <el-icon><Hide /></el-icon>
        </el-button>
      </template>

      <el-button v-if="copyable && value" text size="small" @click="handleCopy">
        <el-icon><CopyDocument /></el-icon>
      </el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { View, Hide, CopyDocument } from '@element-plus/icons-vue'
import { ElMessage } from 'element-plus'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import { useAppStore } from '@/stores/app'

const props = withDefaults(defineProps<{
  label: string
  value: string
  secret?: boolean
  copyable?: boolean
  link?: boolean
  multiline?: boolean
}>(), {
  secret: false,
  copyable: false,
  link: false,
  multiline: false,
})

const appStore = useAppStore()
const showSecret = ref(false)

// 隐藏的值
const maskedValue = computed(() => {
  if (!props.value) return ''
  if (props.value.length <= 8) return '••••••••'
  return props.value.slice(0, 4) + '••••••••' + props.value.slice(-4)
})

// 复制
const handleCopy = async () => {
  try {
    await writeText(props.value)
    ElMessage.success('已复制到剪贴板')

    // 自动清理剪贴板
    if (props.secret && appStore.settings.clipboardClearTime > 0) {
      setTimeout(async () => {
        await writeText('')
      }, appStore.settings.clipboardClearTime * 1000)
    }
  } catch {
    ElMessage.error('复制失败')
  }
}
</script>

<style lang="scss" scoped>
.data-field {
  display: flex;
  align-items: flex-start;
  gap: 16px;

  &.multiline {
    flex-direction: column;
    gap: 8px;
  }
}

.field-label {
  width: 100px;
  flex-shrink: 0;
  font-size: 14px;
  color: var(--text-color-secondary);
  line-height: 32px;

  .multiline & {
    width: auto;
    line-height: 1.5;
  }
}

.field-content {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.field-value {
  font-size: 14px;
  color: var(--text-color-primary);
  line-height: 32px;
  word-break: break-all;

  &.multiline {
    line-height: 1.8;
    white-space: pre-wrap;
  }
}

.field-secret {
  font-family: monospace;
  font-size: 14px;
  color: var(--text-color-regular);
  letter-spacing: 2px;
  line-height: 32px;
}

.field-link {
  font-size: 14px;
  color: var(--primary-color);
  line-height: 32px;
  word-break: break-all;

  &:hover {
    text-decoration: underline;
  }
}

.field-empty {
  font-size: 14px;
  color: var(--text-color-placeholder);
  line-height: 32px;
}
</style>
