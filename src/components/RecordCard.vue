<template>
  <div class="record-card" @click="$emit('click')" @contextmenu.prevent="handleContextMenu">
    <!-- 右键菜单使用 Teleport 渲染到 body -->
    <Teleport to="body">
      <Transition name="context-menu">
        <div
          v-if="showContextMenu"
          class="context-menu-overlay"
          @click="showContextMenu = false"
          @contextmenu.prevent="showContextMenu = false"
        >
          <div
            ref="contextMenuRef"
            class="context-menu"
            :style="{ left: contextMenuPosition.x + 'px', top: contextMenuPosition.y + 'px' }"
            @click.stop
          >
            <div class="context-menu-item" @click="handleContextCommand('copy')">
              <el-icon><CopyDocument /></el-icon>
              <span>复制</span>
            </div>
            <div class="context-menu-item" @click="handleContextCommand('edit')">
              <el-icon><Edit /></el-icon>
              <span>编辑</span>
            </div>
            <div class="context-menu-divider"></div>
            <div class="context-menu-item danger" @click="handleContextCommand('delete')">
              <el-icon><Delete /></el-icon>
              <span>删除</span>
            </div>
          </div>
        </div>
      </Transition>
    </Teleport>

    <!-- 卡片头部 -->
    <div class="card-header">
      <div class="card-icon" :style="{ backgroundColor: `${typeConfig.color}15`, color: typeConfig.color }">
        <el-icon>
          <component :is="typeConfig.icon" />
        </el-icon>
      </div>
      <div class="card-info">
        <h3 class="card-title">{{ record.name }}</h3>
        <span class="card-type">{{ typeConfig.name }}</span>
      </div>
      <div class="card-actions" @click.stop>
        <el-button
          :icon="record.isFavorite ? StarFilled : Star"
          text
          class="action-btn favorite-btn"
          :class="{ 'is-favorite': record.isFavorite }"
          @click="$emit('toggle-favorite')"
        />
        <el-dropdown trigger="click" @command="handleCommand">
          <el-button :icon="MoreFilled" text class="action-btn" />
          <template #dropdown>
            <el-dropdown-menu>
              <el-dropdown-item command="copy">
                <el-icon><CopyDocument /></el-icon>复制
              </el-dropdown-item>
              <el-dropdown-item command="edit">
                <el-icon><Edit /></el-icon>编辑
              </el-dropdown-item>
              <el-dropdown-item command="delete" divided>
                <el-icon><Delete /></el-icon>删除
              </el-dropdown-item>
            </el-dropdown-menu>
          </template>
        </el-dropdown>
      </div>
    </div>

    <!-- 卡片内容 - 根据类型显示不同信息 -->
    <div class="card-content">
      <!-- 服务器 -->
      <template v-if="record.type === RecordType.Server">
        <div class="info-row">
          <span class="info-label">主机</span>
          <span class="info-value selectable">{{ record.data.host }}:{{ record.data.port }}</span>
        </div>
        <div class="info-row">
          <span class="info-label">用户</span>
          <span class="info-value">{{ record.data.username }}</span>
        </div>
      </template>

      <!-- 数据库 -->
      <template v-else-if="record.type === RecordType.Database">
        <div class="info-row">
          <span class="info-label">类型</span>
          <span class="info-value">{{ record.data.dbType }}</span>
        </div>
        <div class="info-row">
          <span class="info-label">主机</span>
          <span class="info-value selectable">{{ record.data.host }}:{{ record.data.port }}</span>
        </div>
      </template>

      <!-- API密钥 -->
      <template v-else-if="record.type === RecordType.ApiKey">
        <div class="info-row">
          <span class="info-label">服务商</span>
          <span class="info-value">{{ record.data.provider }}</span>
        </div>
        <div class="info-row">
          <span class="info-label">密钥</span>
          <span class="info-value secret">{{ maskSecret(record.data.apiKey) }}</span>
        </div>
      </template>

      <!-- 访问地址 -->
      <template v-else-if="record.type === RecordType.WebUrl">
        <div class="info-row">
          <span class="info-label">URL</span>
          <span class="info-value url selectable">{{ record.data.url }}</span>
        </div>
      </template>

      <!-- 代码片段 -->
      <template v-else-if="record.type === RecordType.CodeSnippet">
        <div class="info-row">
          <span class="info-label">语言</span>
          <span class="info-value">{{ record.data.language }}</span>
        </div>
        <div class="code-preview">{{ truncateCode(record.data.code) }}</div>
      </template>

      <!-- 常用命令 -->
      <template v-else-if="record.type === RecordType.Command">
        <div class="command-preview selectable">
          <code>{{ record.data.command }}</code>
        </div>
      </template>

      <!-- 其他类型显示备注 -->
      <template v-else>
        <div v-if="record.notes" class="notes-preview">{{ record.notes }}</div>
        <div v-else class="notes-preview empty">暂无描述</div>
      </template>
    </div>

    <!-- 标签 -->
    <div v-if="recordTags.length > 0" class="card-tags">
      <span
        v-for="tag in recordTags"
        :key="tag.id"
        class="tag"
        :style="{ backgroundColor: `${tag.color}20`, color: tag.color }"
      >
        {{ tag.name }}
      </span>
    </div>

    <!-- 卡片底部 -->
    <div class="card-footer">
      <span class="update-time">{{ formatTime(record.updatedAt) }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, nextTick } from 'vue'
import {
  Star, StarFilled, MoreFilled, CopyDocument, Edit, Delete
} from '@element-plus/icons-vue'
import { useRecordStore } from '@/stores/records'
import { RecordType, RECORD_TYPE_CONFIG, type Record } from '@/types'

const props = defineProps<{
  record: Record
}>()

const emit = defineEmits<{
  click: []
  edit: []
  delete: []
  'toggle-favorite': []
  copy: []
}>()

const recordStore = useRecordStore()

// 右键菜单状态
const showContextMenu = ref(false)
const contextMenuPosition = ref({ x: 0, y: 0 })
const contextMenuRef = ref<HTMLElement | null>(null)

// 类型配置
const typeConfig = computed(() => RECORD_TYPE_CONFIG[props.record.type])

// 记录的标签
const recordTags = computed(() => {
  return recordStore.tags.filter(t => props.record.tagIds.includes(t.id))
})

// 右键菜单处理 - 使用视口坐标
const handleContextMenu = async (e: MouseEvent) => {
  e.preventDefault()

  // 关闭所有可能打开的 dropdown（通过触发全局点击）
  document.body.click()

  // 等待一帧确保 dropdown 已关闭
  await new Promise(resolve => requestAnimationFrame(resolve))

  // 先设置初始位置
  contextMenuPosition.value = {
    x: e.clientX,
    y: e.clientY
  }
  showContextMenu.value = true

  // 等待 DOM 更新后检查边界
  await nextTick()

  if (contextMenuRef.value) {
    const menuRect = contextMenuRef.value.getBoundingClientRect()
    const viewportWidth = window.innerWidth
    const viewportHeight = window.innerHeight

    let x = e.clientX
    let y = e.clientY

    // 检查右边界
    if (x + menuRect.width > viewportWidth) {
      x = viewportWidth - menuRect.width - 8
    }

    // 检查下边界
    if (y + menuRect.height > viewportHeight) {
      y = viewportHeight - menuRect.height - 8
    }

    contextMenuPosition.value = { x, y }
  }
}

// 右键菜单命令处理
const handleContextCommand = (command: string) => {
  showContextMenu.value = false
  switch (command) {
    case 'copy':
      emit('copy')
      break
    case 'edit':
      emit('edit')
      break
    case 'delete':
      emit('delete')
      break
  }
}

// 处理下拉菜单命令
const handleCommand = (command: string) => {
  switch (command) {
    case 'copy':
      emit('copy')
      break
    case 'edit':
      emit('edit')
      break
    case 'delete':
      emit('delete')
      break
  }
}

// 隐藏敏感信息
const maskSecret = (secret: string) => {
  if (!secret) return ''
  if (secret.length <= 8) return '••••••••'
  return secret.slice(0, 4) + '••••••••' + secret.slice(-4)
}

// 截断代码
const truncateCode = (code: string) => {
  const lines = code.split('\n').slice(0, 3)
  let result = lines.join('\n')
  if (result.length > 100) {
    result = result.slice(0, 100) + '...'
  }
  return result
}

// 格式化时间
const formatTime = (timestamp: number) => {
  const date = new Date(timestamp)
  const now = new Date()
  const diff = now.getTime() - date.getTime()

  if (diff < 60000) return '刚刚'
  if (diff < 3600000) return `${Math.floor(diff / 60000)} 分钟前`
  if (diff < 86400000) return `${Math.floor(diff / 3600000)} 小时前`
  if (diff < 604800000) return `${Math.floor(diff / 86400000)} 天前`

  return date.toLocaleDateString('zh-CN')
}
</script>

<style lang="scss" scoped>
.record-card {
  position: relative;
  background-color: var(--bg-color-overlay);
  border-radius: var(--border-radius-large);
  padding: 16px;
  cursor: pointer;
  transition: all 0.2s ease;
  border: 1px solid transparent;

  &:hover {
    border-color: var(--border-color-light);
    background-color: color-mix(in srgb, var(--bg-color-overlay) 95%, var(--primary-color) 5%);

    .card-actions {
      opacity: 1;
    }
  }
}

.card-header {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  margin-bottom: 12px;
}

.card-icon {
  width: 40px;
  height: 40px;
  border-radius: 10px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;

  .el-icon {
    font-size: 20px;
  }
}

.card-info {
  flex: 1;
  min-width: 0;
}

.card-title {
  font-size: 15px;
  font-weight: 500;
  color: var(--text-color-primary);
  margin: 0 0 4px 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.card-type {
  font-size: 12px;
  color: var(--text-color-secondary);
}

.card-actions {
  display: flex;
  gap: 4px;
  opacity: 0;
  transition: opacity 0.2s;
}

.action-btn {
  padding: 6px;
  height: auto;

  &.favorite-btn.is-favorite {
    color: #F6C343;
  }
}

.card-content {
  margin-bottom: 12px;
}

.info-row {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 6px;
  font-size: 13px;

  &:last-child {
    margin-bottom: 0;
  }
}

.info-label {
  color: var(--text-color-secondary);
  flex-shrink: 0;
  min-width: 40px;
}

.info-value {
  color: var(--text-color-regular);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;

  &.secret {
    font-family: monospace;
    letter-spacing: 1px;
  }

  &.url {
    color: var(--primary-color);
  }
}

.code-preview {
  background-color: var(--bg-color);
  padding: 8px 12px;
  border-radius: var(--border-radius-small);
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 12px;
  color: var(--text-color-regular);
  white-space: pre-wrap;
  word-break: break-all;
  max-height: 60px;
  overflow: hidden;
}

.command-preview {
  background-color: #1e1e1e;
  padding: 8px 12px;
  border-radius: var(--border-radius-small);

  code {
    font-family: 'JetBrains Mono', 'Fira Code', monospace;
    font-size: 12px;
    color: #d4d4d4;
    background: none;
    padding: 0;
  }
}

.notes-preview {
  font-size: 13px;
  color: var(--text-color-secondary);
  line-height: 1.5;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;

  &.empty {
    color: var(--text-color-placeholder);
    font-style: italic;
  }
}

.card-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-bottom: 12px;
}

.tag {
  font-size: 11px;
  padding: 2px 8px;
  border-radius: 10px;
}

.card-footer {
  display: flex;
  align-items: center;
  justify-content: flex-end;
}

.update-time {
  font-size: 12px;
  color: var(--text-color-placeholder);
}

// 右键菜单样式
.context-menu-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 2000;
}

.context-menu {
  position: fixed;
  z-index: 2001;
  min-width: 140px;
  background-color: var(--bg-color-overlay);
  border: 1px solid var(--border-color-lighter);
  border-radius: var(--border-radius-base);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
  padding: 4px 0;
}

.context-menu-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 16px;
  font-size: 13px;
  color: var(--text-color-regular);
  cursor: pointer;
  transition: background-color 0.15s;

  &:hover {
    background-color: var(--bg-color);
  }

  .el-icon {
    font-size: 15px;
  }

  &.danger {
    color: var(--danger-color);

    &:hover {
      background-color: color-mix(in srgb, var(--danger-color) 10%, transparent);
    }
  }
}

.context-menu-divider {
  height: 1px;
  background-color: var(--border-color-lighter);
  margin: 4px 0;
}

// 右键菜单过渡动画
.context-menu-enter-active,
.context-menu-leave-active {
  transition: opacity 0.15s ease;

  .context-menu {
    transition: transform 0.15s ease, opacity 0.15s ease;
  }
}

.context-menu-enter-from,
.context-menu-leave-to {
  opacity: 0;

  .context-menu {
    transform: scale(0.95);
    opacity: 0;
  }
}
</style>
