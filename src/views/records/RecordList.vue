<template>
  <div class="record-list-page">
    <!-- 页面头部 -->
    <div class="page-header">
      <div class="header-left">
        <h1 class="page-title">
          <el-icon v-if="currentTypeConfig" :style="{ color: currentTypeConfig.color }">
            <component :is="currentTypeConfig.icon" />
          </el-icon>
          {{ pageTitle }}
        </h1>
        <span class="record-count">{{ filteredRecords.length }} 条记录</span>
      </div>
      <div class="header-right">
        <el-button type="primary" :icon="Plus" @click="handleCreate">
          新建记录
        </el-button>
      </div>
    </div>

    <!-- 记录列表 -->
    <div class="record-list">
      <template v-if="filteredRecords.length > 0">
        <RecordCard
          v-for="record in filteredRecords"
          :key="record.id"
          :record="record"
          class="animate-slide-up"
          @click="handleView(record)"
          @edit="handleEdit(record)"
          @delete="handleDelete(record)"
          @toggle-favorite="handleToggleFavorite(record)"
          @copy="handleCopy(record)"
        />
      </template>
      <div v-else class="empty-state animate-fade-in">
        <el-icon class="empty-icon"><DocumentAdd /></el-icon>
        <p class="empty-text">暂无记录</p>
        <p class="empty-hint">点击右上角按钮创建第一条记录</p>
      </div>
    </div>

    <!-- 新建/编辑对话框 -->
    <RecordDialog
      v-model="showDialog"
      :record="editingRecord"
      :default-type="defaultType"
      :default-folder-id="defaultFolderId"
      :default-tag-ids="defaultTagIds"
      @saved="handleSaved"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Plus, DocumentAdd } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { useRecordStore } from '@/stores/records'
import { useAppStore } from '@/stores/app'
import { RecordType, RECORD_TYPE_CONFIG, type Record } from '@/types'
import RecordCard from '@/components/RecordCard.vue'
import RecordDialog from '@/components/RecordDialog.vue'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'

const route = useRoute()
const router = useRouter()
const recordStore = useRecordStore()
const appStore = useAppStore()

const showDialog = ref(false)
const editingRecord = ref<Record | null>(null)

// 当前类型
const currentType = computed(() => route.params.type as string)

// 类型配置
const currentTypeConfig = computed(() => {
  if (currentType.value === 'all' || currentType.value === 'favorites') {
    return null
  }
  return RECORD_TYPE_CONFIG[currentType.value as RecordType]
})

// 页面标题
const pageTitle = computed(() => {
  if (currentType.value === 'all') return '全部记录'
  if (currentType.value === 'favorites') return '收藏'
  return currentTypeConfig.value?.name || '记录'
})

// 默认类型
const defaultType = computed(() => {
  if (currentType.value === 'all' || currentType.value === 'favorites') {
    return RecordType.Server
  }
  return currentType.value as RecordType
})

// 默认文件夹（当前选中的文件夹）
const defaultFolderId = computed(() => {
  return recordStore.currentFolderId
})

// 默认标签（当前选中的标签）
const defaultTagIds = computed(() => {
  return recordStore.currentTagId ? [recordStore.currentTagId] : []
})

// 过滤后的记录
const filteredRecords = computed(() => {
  let records = [...recordStore.filteredRecords]

  // 搜索过滤
  if (appStore.currentSearchQuery) {
    records = recordStore.searchRecords(appStore.currentSearchQuery)
  }

  return records
})

// 新建记录
const handleCreate = () => {
  editingRecord.value = null
  showDialog.value = true
}

// 查看记录
const handleView = (record: Record) => {
  router.push(`/record/${record.id}`)
}

// 编辑记录
const handleEdit = (record: Record) => {
  editingRecord.value = record
  showDialog.value = true
}

// 删除记录
const handleDelete = async (record: Record) => {
  try {
    await ElMessageBox.confirm(
      `确定要删除"${record.name}"吗？此操作不可恢复。`,
      '删除确认',
      {
        confirmButtonText: '删除',
        cancelButtonText: '取消',
        type: 'warning',
      }
    )
    await recordStore.deleteRecord(record.id)
    ElMessage.success('删除成功')
  } catch {
    // 用户取消
  }
}

// 切换收藏
const handleToggleFavorite = async (record: Record) => {
  await recordStore.toggleFavorite(record.id)
}

// 复制
const handleCopy = async (record: Record) => {
  let textToCopy = ''

  // 根据类型复制不同内容
  switch (record.type) {
    case RecordType.Server:
      textToCopy = (record as any).data.password
      break
    case RecordType.Database:
      textToCopy = (record as any).data.connectionString || (record as any).data.password
      break
    case RecordType.ApiKey:
      textToCopy = (record as any).data.apiKey
      break
    case RecordType.WebUrl:
      textToCopy = (record as any).data.url
      break
    case RecordType.CodeSnippet:
      textToCopy = (record as any).data.code
      break
    case RecordType.Command:
      textToCopy = (record as any).data.command
      break
    default:
      textToCopy = record.name
  }

  try {
    await writeText(textToCopy)
    ElMessage.success('已复制到剪贴板')

    // 自动清理剪贴板
    if (appStore.settings.clipboardClearTime > 0) {
      setTimeout(async () => {
        await writeText('')
      }, appStore.settings.clipboardClearTime * 1000)
    }
  } catch {
    ElMessage.error('复制失败')
  }
}

// 保存后刷新
const handleSaved = () => {
  showDialog.value = false
  editingRecord.value = null
}
</script>

<style lang="scss" scoped>
.record-list-page {
  height: 100%;
  display: flex;
  flex-direction: column;
  padding: 20px 24px;
}

.page-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 20px;
  flex-shrink: 0;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 12px;
}

.page-title {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 20px;
  font-weight: 600;
  color: var(--text-color-primary);
  margin: 0;

  .el-icon {
    font-size: 24px;
  }
}

.record-count {
  font-size: 14px;
  color: var(--text-color-secondary);
  padding: 4px 12px;
  background-color: var(--bg-color-overlay);
  border-radius: 12px;
}

.record-list {
  flex: 1;
  overflow-y: auto;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
  gap: 16px;
  align-content: start;
  padding-bottom: 20px;
}

.empty-state {
  grid-column: 1 / -1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 60px 20px;
  color: var(--text-color-secondary);

  .empty-icon {
    font-size: 64px;
    margin-bottom: 16px;
    opacity: 0.5;
  }

  .empty-text {
    font-size: 16px;
    margin-bottom: 8px;
  }

  .empty-hint {
    font-size: 14px;
    color: var(--text-color-placeholder);
  }
}
</style>
