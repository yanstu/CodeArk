<template>
  <el-dialog
    v-model="visible"
    title="发现新版本"
    width="500px"
    :close-on-click-modal="!isDownloading"
    :close-on-press-escape="!isDownloading"
    :show-close="!isDownloading"
    destroy-on-close
  >
    <div class="update-content">
      <!-- 版本信息 -->
      <div class="version-info">
        <div class="version-badge">
          <span class="version-label">新版本</span>
          <span class="version-number">v{{ updateInfo?.version }}</span>
        </div>
        <div v-if="updateInfo?.publish_date" class="publish-date">
          发布于 {{ formatDate(updateInfo.publish_date) }}
        </div>
      </div>

      <!-- 下载进度 -->
      <div v-if="isDownloading" class="download-progress">
        <div class="progress-header">
          <span>正在下载更新...</span>
          <span class="progress-percent">{{ downloadProgress.percentage.toFixed(1) }}%</span>
        </div>
        <el-progress
          :percentage="downloadProgress.percentage"
          :stroke-width="8"
          :show-text="false"
          color="#409EFF"
        />
        <div class="progress-detail">
          <span>{{ formatBytes(downloadProgress.downloaded) }} / {{ formatBytes(downloadProgress.total) }}</span>
          <span>{{ downloadProgress.speed }}</span>
        </div>
      </div>

      <!-- 检查中 -->
      <div v-else-if="isChecking" class="checking-status">
        <el-icon class="is-loading"><Loading /></el-icon>
        <span>正在准备下载...</span>
      </div>

      <!-- 更新说明 -->
      <div v-else class="release-notes">
        <div class="notes-title">更新内容</div>
        <div class="notes-content" v-html="renderedNotes"></div>
      </div>
    </div>

    <template #footer>
      <div class="dialog-footer">
        <template v-if="isDownloading">
          <el-button @click="handleCancelDownload">取消下载</el-button>
        </template>
        <template v-else-if="!isChecking">
          <el-button @click="handleIgnoreVersion">忽略此版本</el-button>
          <el-button @click="handleLater">稍后提醒</el-button>
          <el-button type="primary" @click="handleUpdate">立即更新</el-button>
        </template>
      </div>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import { Loading } from '@element-plus/icons-vue'
import { ElMessage } from 'element-plus'
import { marked } from 'marked'
import type { UpdateCheckResult, DownloadProgress } from '@/types'
import { UpdateService } from '@/services/update'

const props = defineProps<{
  modelValue: boolean
  updateInfo: UpdateCheckResult | null
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
}>()

const visible = computed({
  get: () => props.modelValue,
  set: (value) => emit('update:modelValue', value)
})

const isChecking = ref(false)
const isDownloading = ref(false)
const downloadProgress = ref<DownloadProgress>({
  downloaded: 0,
  total: 0,
  percentage: 0,
  speed: '0 B/s'
})

// 渲染 Markdown
const renderedNotes = computed(() => {
  if (!props.updateInfo?.release_notes) {
    return '<p>暂无更新说明</p>'
  }
  return marked(props.updateInfo.release_notes)
})

// 格式化日期
const formatDate = (dateStr: string) => {
  try {
    const date = new Date(dateStr)
    return date.toLocaleDateString('zh-CN')
  } catch {
    return dateStr
  }
}

// 格式化字节
const formatBytes = (bytes: number) => {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
}

// 处理更新
const handleUpdate = async () => {
  if (!props.updateInfo?.download_url) return

  try {
    isChecking.value = true

    // 检查是否已下载
    const existingFile = await UpdateService.isUpdateDownloaded(props.updateInfo.download_url)
    if (existingFile) {
      // 文件已存在，直接打开安装包
      await UpdateService.openInstaller(existingFile)
      await UpdateService.exitApp()
      return
    }

    // 获取文件信息
    const fileInfo = await UpdateService.getFileInfo(props.updateInfo.download_url)

    // 初始化下载进度
    downloadProgress.value = {
      downloaded: 0,
      total: fileInfo.size,
      percentage: 0,
      speed: '0 B/s'
    }

    isChecking.value = false
    isDownloading.value = true

    // 执行下载
    const filePath = await UpdateService.downloadUpdate(
      props.updateInfo.download_url,
      (progress) => {
        downloadProgress.value = progress
      }
    )

    // 打开安装包并退出应用
    await UpdateService.openInstaller(filePath)
    await UpdateService.exitApp()
  } catch (error) {
    console.error('更新失败:', error)
    ElMessage.error('更新失败: ' + (error as Error).message)
    isDownloading.value = false
    isChecking.value = false
  }
}

// 取消下载
const handleCancelDownload = async () => {
  try {
    await UpdateService.cancelDownload()
    isDownloading.value = false
    downloadProgress.value = {
      downloaded: 0,
      total: 0,
      percentage: 0,
      speed: '0 B/s'
    }
    visible.value = false
  } catch (error) {
    console.error('取消下载失败:', error)
    isDownloading.value = false
  }
}

// 忽略此版本
const handleIgnoreVersion = async () => {
  if (props.updateInfo?.version) {
    try {
      await UpdateService.ignoreVersion(props.updateInfo.version)
      ElMessage.success('已忽略此版本')
    } catch (error) {
      console.error('忽略版本失败:', error)
    }
  }
  visible.value = false
}

// 稍后提醒
const handleLater = () => {
  visible.value = false
}

// 重置状态
watch(visible, (val) => {
  if (!val) {
    isChecking.value = false
    isDownloading.value = false
    downloadProgress.value = {
      downloaded: 0,
      total: 0,
      percentage: 0,
      speed: '0 B/s'
    }
  }
})
</script>

<style lang="scss" scoped>
.update-content {
  padding: 0 4px;
}

.version-info {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 20px;
  padding: 16px;
  background: linear-gradient(135deg, rgba(64, 158, 255, 0.1), rgba(103, 194, 58, 0.1));
  border-radius: var(--border-radius-base);
}

.version-badge {
  display: flex;
  align-items: center;
  gap: 8px;
}

.version-label {
  font-size: 12px;
  color: var(--text-color-secondary);
}

.version-number {
  font-size: 20px;
  font-weight: 600;
  color: var(--primary-color);
}

.publish-date {
  font-size: 13px;
  color: var(--text-color-secondary);
}

.download-progress {
  padding: 16px;
  background-color: var(--bg-color);
  border-radius: var(--border-radius-base);
}

.progress-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 12px;
  font-size: 14px;
  color: var(--text-color-regular);
}

.progress-percent {
  font-weight: 500;
  color: var(--primary-color);
}

.progress-detail {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-top: 8px;
  font-size: 12px;
  color: var(--text-color-secondary);
}

.checking-status {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding: 40px 0;
  color: var(--text-color-secondary);
  font-size: 14px;

  .el-icon {
    font-size: 18px;
  }
}

.release-notes {
  max-height: 300px;
  overflow-y: auto;
}

.notes-title {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-color-primary);
  margin-bottom: 12px;
}

.notes-content {
  font-size: 14px;
  line-height: 1.8;
  color: var(--text-color-regular);

  :deep(h1), :deep(h2), :deep(h3) {
    font-size: 15px;
    font-weight: 500;
    color: var(--text-color-primary);
    margin: 16px 0 8px;

    &:first-child {
      margin-top: 0;
    }
  }

  :deep(ul), :deep(ol) {
    padding-left: 20px;
    margin: 8px 0;
  }

  :deep(li) {
    margin: 4px 0;
  }

  :deep(code) {
    background-color: var(--bg-color);
    padding: 2px 6px;
    border-radius: 4px;
    font-family: 'JetBrains Mono', 'Fira Code', monospace;
    font-size: 13px;
  }

  :deep(p) {
    margin: 8px 0;
  }
}

.dialog-footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
</style>
