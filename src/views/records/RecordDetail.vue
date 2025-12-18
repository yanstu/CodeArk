<template>
  <div class="record-detail-page">
    <div v-if="record" class="detail-content animate-fade-in">
      <!-- 页面头部 -->
      <div class="detail-header">
        <el-button :icon="ArrowLeft" text @click="router.back()">返回</el-button>
        <div class="header-actions">
          <el-button :icon="record.isFavorite ? StarFilled : Star" text @click="handleToggleFavorite">
            {{ record.isFavorite ? '取消收藏' : '收藏' }}
          </el-button>
          <el-button :icon="Edit" text @click="handleEdit">编辑</el-button>
          <el-button :icon="Delete" text type="danger" @click="handleDelete">删除</el-button>
        </div>
      </div>

      <!-- 记录信息 -->
      <div class="detail-card">
        <div class="card-header">
          <div class="record-icon" :style="{ backgroundColor: `${typeConfig.color}15`, color: typeConfig.color }">
            <el-icon size="32">
              <component :is="typeConfig.icon" />
            </el-icon>
          </div>
          <div class="record-meta">
            <h1 class="record-name">{{ record.name }}</h1>
            <div class="record-info">
              <span class="record-type">{{ typeConfig.name }}</span>
              <span class="divider">·</span>
              <span class="record-time">更新于 {{ formatDate(record.updatedAt) }}</span>
            </div>
          </div>
        </div>

        <!-- 标签 -->
        <div v-if="recordTags.length > 0" class="record-tags">
          <span
            v-for="tag in recordTags"
            :key="tag.id"
            class="tag"
            :style="{ backgroundColor: `${tag.color}20`, color: tag.color }"
          >
            {{ tag.name }}
          </span>
        </div>

        <!-- 数据字段 -->
        <div class="data-section">
          <template v-if="record.type === RecordType.Server">
            <DataField label="协议" :value="(record as any).data.protocol.toUpperCase()" />
            <DataField label="主机地址" :value="(record as any).data.host" copyable />
            <DataField label="端口" :value="String((record as any).data.port)" copyable />
            <DataField label="用户名" :value="(record as any).data.username" copyable />
            <DataField label="密码" :value="(record as any).data.password" secret copyable />
            <DataField v-if="(record as any).data.privateKey" label="私钥" :value="(record as any).data.privateKey" secret copyable multiline />
          </template>

          <template v-else-if="record.type === RecordType.Database">
            <DataField label="数据库类型" :value="(record as any).data.dbType" />
            <DataField label="主机地址" :value="(record as any).data.host" copyable />
            <DataField label="端口" :value="String((record as any).data.port)" copyable />
            <DataField label="数据库名" :value="(record as any).data.database" copyable />
            <DataField label="用户名" :value="(record as any).data.username" copyable />
            <DataField label="密码" :value="(record as any).data.password" secret copyable />
            <DataField v-if="(record as any).data.connectionString" label="连接字符串" :value="(record as any).data.connectionString" copyable multiline />
          </template>

          <template v-else-if="record.type === RecordType.ApiKey">
            <DataField label="服务商" :value="(record as any).data.provider" />
            <DataField label="API Key" :value="(record as any).data.apiKey" secret copyable />
            <DataField v-if="(record as any).data.secretKey" label="Secret Key" :value="(record as any).data.secretKey" secret copyable />
            <DataField v-if="(record as any).data.accessToken" label="Access Token" :value="(record as any).data.accessToken" secret copyable />
            <DataField v-if="(record as any).data.expiresAt" label="过期时间" :value="formatDate((record as any).data.expiresAt)" />
            <DataField v-if="(record as any).data.docUrl" label="文档链接" :value="(record as any).data.docUrl" link />
          </template>

          <template v-else-if="record.type === RecordType.WebUrl">
            <DataField label="URL" :value="(record as any).data.url" link copyable />
            <DataField v-if="(record as any).data.username" label="用户名" :value="(record as any).data.username" copyable />
            <DataField v-if="(record as any).data.password" label="密码" :value="(record as any).data.password" secret copyable />
            <DataField v-if="(record as any).data.description" label="描述" :value="(record as any).data.description" multiline />
          </template>

          <template v-else-if="record.type === RecordType.CodeSnippet">
            <DataField label="编程语言" :value="(record as any).data.language" />
            <div class="code-block">
              <div class="code-header">
                <span>代码</span>
                <el-button size="small" text @click="copyCode">复制代码</el-button>
              </div>
              <div class="code-content">
                <CodeEditor :model-value="(record as any).data.code" :language="(record as any).data.language" readonly />
              </div>
            </div>
            <DataField v-if="(record as any).data.description" label="描述" :value="(record as any).data.description" multiline />
          </template>

          <template v-else-if="record.type === RecordType.Command">
            <div class="command-block">
              <div class="command-header">
                <span>命令</span>
                <el-button size="small" text @click="copyCommand">复制命令</el-button>
              </div>
              <div class="command-content">
                <code>{{ (record as any).data.command }}</code>
              </div>
            </div>
            <DataField v-if="(record as any).data.params" label="参数说明" :value="(record as any).data.params" multiline />
            <DataField v-if="(record as any).data.platform" label="适用平台" :value="(record as any).data.platform" />
            <DataField v-if="(record as any).data.description" label="描述" :value="(record as any).data.description" multiline />
          </template>
        </div>

        <!-- 备注 -->
        <div v-if="record.notes" class="notes-section">
          <h3 class="section-title">备注</h3>
          <div class="notes-content selectable">{{ record.notes }}</div>
        </div>
      </div>
    </div>

    <!-- 加载中 -->
    <div v-else class="loading-state">
      <el-icon class="is-loading" size="32"><Loading /></el-icon>
    </div>

    <!-- 编辑对话框 -->
    <RecordDialog
      v-model="showEditDialog"
      :record="record"
      @saved="handleSaved"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ArrowLeft, Star, StarFilled, Edit, Delete, Loading } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import { useRecordStore } from '@/stores/records'
import { RecordType, RECORD_TYPE_CONFIG } from '@/types'
import DataField from '@/components/DataField.vue'
import CodeEditor from '@/components/CodeEditor.vue'
import RecordDialog from '@/components/RecordDialog.vue'

const route = useRoute()
const router = useRouter()
const recordStore = useRecordStore()

const showEditDialog = ref(false)

// 当前记录
const record = computed(() => {
  const id = route.params.id as string
  return recordStore.getRecordById(id)
})

// 类型配置
const typeConfig = computed(() => {
  if (!record.value) return RECORD_TYPE_CONFIG[RecordType.Server]
  return RECORD_TYPE_CONFIG[record.value.type]
})

// 记录的标签
const recordTags = computed(() => {
  if (!record.value) return []
  return recordStore.tags.filter(t => record.value!.tagIds.includes(t.id))
})

// 格式化日期
const formatDate = (timestamp: number) => {
  return new Date(timestamp).toLocaleString('zh-CN')
}

// 切换收藏
const handleToggleFavorite = async () => {
  if (record.value) {
    await recordStore.toggleFavorite(record.value.id)
  }
}

// 编辑
const handleEdit = () => {
  showEditDialog.value = true
}

// 删除
const handleDelete = async () => {
  if (!record.value) return

  try {
    await ElMessageBox.confirm(
      `确定要删除"${record.value.name}"吗？此操作不可恢复。`,
      '删除确认',
      {
        confirmButtonText: '删除',
        cancelButtonText: '取消',
        type: 'warning',
      }
    )
    await recordStore.deleteRecord(record.value.id)
    ElMessage.success('删除成功')
    router.back()
  } catch {
    // 用户取消
  }
}

// 保存后刷新
const handleSaved = () => {
  showEditDialog.value = false
}

// 复制代码
const copyCode = async () => {
  if (record.value?.type === RecordType.CodeSnippet) {
    await writeText((record.value as any).data.code)
    ElMessage.success('已复制到剪贴板')
  }
}

// 复制命令
const copyCommand = async () => {
  if (record.value?.type === RecordType.Command) {
    await writeText((record.value as any).data.command)
    ElMessage.success('已复制到剪贴板')
  }
}
</script>

<style lang="scss" scoped>
.record-detail-page {
  height: 100%;
  overflow-y: auto;
  padding: 20px 24px;
}

.detail-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 20px;
}

.header-actions {
  display: flex;
  gap: 8px;
}

.detail-card {
  background-color: var(--bg-color-overlay);
  border-radius: var(--border-radius-large);
  padding: 24px;
}

.card-header {
  display: flex;
  gap: 16px;
  margin-bottom: 20px;
}

.record-icon {
  width: 64px;
  height: 64px;
  border-radius: 16px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.record-meta {
  flex: 1;
}

.record-name {
  font-size: 24px;
  font-weight: 600;
  color: var(--text-color-primary);
  margin: 0 0 8px 0;
}

.record-info {
  display: flex;
  align-items: center;
  gap: 8px;
  color: var(--text-color-secondary);
  font-size: 14px;
}

.divider {
  color: var(--border-color);
}

.record-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-bottom: 24px;
  padding-bottom: 24px;
  border-bottom: 1px solid var(--border-color-lighter);
}

.tag {
  font-size: 13px;
  padding: 4px 12px;
  border-radius: 12px;
}

.data-section {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.code-block,
.command-block {
  background-color: var(--bg-color);
  border-radius: var(--border-radius-base);
  overflow: hidden;
}

.code-header,
.command-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 16px;
  background-color: var(--border-color-lighter);
  font-size: 13px;
  color: var(--text-color-secondary);
}

.code-content {
  height: 300px;
}

.command-content {
  padding: 16px;
  background-color: #1e1e1e;

  code {
    font-family: 'JetBrains Mono', 'Fira Code', monospace;
    font-size: 14px;
    color: #d4d4d4;
    background: none;
    padding: 0;
    white-space: pre-wrap;
    word-break: break-all;
  }
}

.notes-section {
  margin-top: 24px;
  padding-top: 24px;
  border-top: 1px solid var(--border-color-lighter);
}

.section-title {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-color-secondary);
  margin: 0 0 12px 0;
}

.notes-content {
  font-size: 14px;
  line-height: 1.8;
  color: var(--text-color-regular);
  white-space: pre-wrap;
}

.loading-state {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 200px;
  color: var(--text-color-placeholder);
}
</style>
