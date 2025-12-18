<template>
  <aside class="sidebar" :class="{ 'is-collapsed': appStore.sidebarCollapsed }">
    <!-- 快捷操作 -->
    <div class="sidebar-section">
      <div class="nav-item" :class="{ active: isAllActive }" @click="handleFilter('all')">
        <el-icon><Grid /></el-icon>
        <span class="nav-text">全部</span>
        <span class="nav-count">{{ recordStore.records.length }}</span>
      </div>
      <div class="nav-item" :class="{ active: isFavoritesActive }" @click="handleFilter('favorites')">
        <el-icon><Star /></el-icon>
        <span class="nav-text">收藏</span>
        <span class="nav-count">{{ favoriteCount }}</span>
      </div>
    </div>

    <!-- 文件夹 -->
    <div class="sidebar-section">
      <div class="section-header">
        <span class="section-title">文件夹</span>
        <el-button text size="small" class="section-btn" @click="showFolderDialog = true">
          <el-icon><Plus /></el-icon>
        </el-button>
      </div>
      <div class="folder-list">
        <div
          v-for="folder in recordStore.folders"
          :key="folder.id"
          class="nav-item"
          :class="{ active: isFolderActive(folder.id) }"
          @click="handleFolderClick(folder.id)"
          @contextmenu.prevent="handleFolderContextMenu($event, folder)"
        >
          <el-icon :style="{ color: folder.color }"><Folder /></el-icon>
          <span class="nav-text">{{ folder.name }}</span>
          <span class="nav-count">{{ getFolderCount(folder.id) }}</span>
        </div>
        <div v-if="recordStore.folders.length === 0" class="empty-hint">
          暂无文件夹
        </div>
      </div>
    </div>

    <!-- 标签 -->
    <div class="sidebar-section">
      <div class="section-header">
        <span class="section-title">标签</span>
        <el-button text size="small" class="section-btn" @click="showTagDialog = true">
          <el-icon><Plus /></el-icon>
        </el-button>
      </div>
      <div class="tag-list">
        <div
          v-for="tag in recordStore.tags"
          :key="tag.id"
          class="tag-item"
          :class="{ active: isTagActive(tag.id) }"
          @click="handleTagClick(tag.id)"
          @contextmenu.prevent="handleTagContextMenu($event, tag)"
        >
          <span class="tag-dot" :style="{ backgroundColor: tag.color }"></span>
          <span class="tag-name">{{ tag.name }}</span>
        </div>
        <div v-if="recordStore.tags.length === 0" class="empty-hint">
          暂无标签
        </div>
      </div>
    </div>

    <!-- 记录类型 -->
    <div class="sidebar-section types-section">
      <div class="section-header">
        <span class="section-title">记录类型</span>
      </div>
      <div class="type-list">
        <div
          v-for="config in typeConfigs"
          :key="config.type"
          class="nav-item"
          :class="{ active: isTypeActive(config.type) }"
          @click="handleFilter(config.type)"
        >
          <el-icon :style="{ color: config.color }">
            <component :is="config.icon" />
          </el-icon>
          <span class="nav-text">{{ config.name }}</span>
          <span class="nav-count">{{ getTypeCount(config.type) }}</span>
        </div>
      </div>
    </div>

    <!-- 底部设置 -->
    <div class="sidebar-footer">
      <div class="nav-item" @click="router.push('/settings')">
        <el-icon><Setting /></el-icon>
        <span class="nav-text">设置</span>
      </div>
    </div>

    <!-- 文件夹对话框 -->
    <el-dialog
      v-model="showFolderDialog"
      :title="editingFolder ? '编辑文件夹' : '新建文件夹'"
      width="400px"
      destroy-on-close
    >
      <el-form :model="folderForm" label-width="80px">
        <el-form-item label="名称">
          <el-input v-model="folderForm.name" placeholder="请输入文件夹名称" />
        </el-form-item>
        <el-form-item label="颜色">
          <el-color-picker v-model="folderForm.color" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showFolderDialog = false">取消</el-button>
        <el-button type="primary" @click="handleSaveFolder">保存</el-button>
      </template>
    </el-dialog>

    <!-- 标签对话框 -->
    <el-dialog
      v-model="showTagDialog"
      :title="editingTag ? '编辑标签' : '新建标签'"
      width="400px"
      destroy-on-close
    >
      <el-form :model="tagForm" label-width="80px">
        <el-form-item label="名称">
          <el-input v-model="tagForm.name" placeholder="请输入标签名称" />
        </el-form-item>
        <el-form-item label="颜色">
          <el-color-picker v-model="tagForm.color" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showTagDialog = false">取消</el-button>
        <el-button type="primary" @click="handleSaveTag">保存</el-button>
      </template>
    </el-dialog>
  </aside>
</template>

<script setup lang="ts">
import { ref, computed, reactive } from 'vue'
import { useRouter } from 'vue-router'
import {
  Grid, Star, Plus, Folder, Setting
} from '@element-plus/icons-vue'
import { ElMessage } from 'element-plus'
import { useAppStore } from '@/stores/app'
import { useRecordStore } from '@/stores/records'
import { RecordType, RECORD_TYPE_CONFIG, type Folder as FolderType, type Tag } from '@/types'

const router = useRouter()
const appStore = useAppStore()
const recordStore = useRecordStore()

// 类型配置列表
const typeConfigs = Object.values(RECORD_TYPE_CONFIG)

// 计算属性
const favoriteCount = computed(() => recordStore.records.filter(r => r.isFavorite).length)

// 判断当前选中状态（使用 store 中的状态）
const isAllActive = computed(() =>
  recordStore.currentType === 'all' && !recordStore.currentFolderId && !recordStore.currentTagId
)

const isFavoritesActive = computed(() =>
  recordStore.currentType === 'favorites' && !recordStore.currentFolderId && !recordStore.currentTagId
)

const isTypeActive = (type: RecordType) => {
  return recordStore.currentType === type && !recordStore.currentFolderId && !recordStore.currentTagId
}

const isFolderActive = (folderId: string) => {
  return recordStore.currentFolderId === folderId
}

const isTagActive = (tagId: string) => {
  return recordStore.currentTagId === tagId
}

const getFolderCount = (folderId: string) => {
  return recordStore.records.filter(r => r.folderId === folderId).length
}

const getTypeCount = (type: RecordType) => {
  return recordStore.records.filter(r => r.type === type).length
}

// 过滤处理
const handleFilter = (type: RecordType | 'all' | 'favorites') => {
  recordStore.setFilter(type, undefined, undefined)
  router.push(`/records/${type}`)
}

const handleFolderClick = (folderId: string) => {
  if (recordStore.currentFolderId === folderId) {
    // 取消选中文件夹，回到全部
    recordStore.setFilter('all', undefined, undefined)
  } else {
    // 选中文件夹，清除类型和标签的特殊选中状态
    recordStore.setFilter('all', folderId, undefined)
  }
  router.push('/records/all')
}

const handleTagClick = (tagId: string) => {
  if (recordStore.currentTagId === tagId) {
    // 取消选中标签
    recordStore.setFilter(recordStore.currentType, recordStore.currentFolderId, undefined)
  } else {
    // 选中标签
    recordStore.setFilter(recordStore.currentType, recordStore.currentFolderId, tagId)
  }
}

// 文件夹管理
const showFolderDialog = ref(false)
const editingFolder = ref<FolderType | null>(null)
const folderForm = reactive({
  name: '',
  color: '#409EFF',
})

const handleFolderContextMenu = (_event: MouseEvent, folder: FolderType) => {
  // 可以在这里添加右键菜单
  editingFolder.value = folder
  folderForm.name = folder.name
  folderForm.color = folder.color || '#409EFF'
  showFolderDialog.value = true
}

const handleSaveFolder = async () => {
  if (!folderForm.name.trim()) {
    ElMessage.warning('请输入文件夹名称')
    return
  }

  if (editingFolder.value) {
    await recordStore.updateFolder(editingFolder.value.id, {
      name: folderForm.name,
      color: folderForm.color,
    })
  } else {
    await recordStore.createFolder({
      name: folderForm.name,
      color: folderForm.color,
    })
  }

  showFolderDialog.value = false
  editingFolder.value = null
  folderForm.name = ''
  folderForm.color = '#409EFF'
}

// 标签管理
const showTagDialog = ref(false)
const editingTag = ref<Tag | null>(null)
const tagForm = reactive({
  name: '',
  color: '#409EFF',
})

const handleTagContextMenu = (_event: MouseEvent, tag: Tag) => {
  editingTag.value = tag
  tagForm.name = tag.name
  tagForm.color = tag.color
  showTagDialog.value = true
}

const handleSaveTag = async () => {
  if (!tagForm.name.trim()) {
    ElMessage.warning('请输入标签名称')
    return
  }

  if (editingTag.value) {
    await recordStore.updateTag(editingTag.value.id, {
      name: tagForm.name,
      color: tagForm.color,
    })
  } else {
    await recordStore.createTag({
      name: tagForm.name,
      color: tagForm.color,
    })
  }

  showTagDialog.value = false
  editingTag.value = null
  tagForm.name = ''
  tagForm.color = '#409EFF'
}
</script>

<style lang="scss" scoped>
.sidebar {
  width: var(--sidebar-width);
  height: 100%;
  background-color: var(--bg-color-overlay);
  border-right: 1px solid var(--border-color-lighter);
  display: flex;
  flex-direction: column;
  transition: width var(--transition-duration) var(--transition-timing);
  overflow: hidden;

  &.is-collapsed {
    width: var(--sidebar-width-collapsed);

    .nav-text,
    .nav-count,
    .section-title,
    .section-btn,
    .tag-name {
      opacity: 0;
      width: 0;
    }
  }
}

.sidebar-section {
  padding: 12px 8px;
  border-bottom: 1px solid var(--border-color-lighter);

  &:last-of-type {
    border-bottom: none;
  }

  &.types-section {
    flex: 1;
    overflow-y: auto;
    overflow-x: hidden;
  }
}

.section-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 8px;
  margin-bottom: 8px;
}

.section-title {
  font-size: 12px;
  font-weight: 500;
  color: var(--text-color-secondary);
  text-transform: uppercase;
  letter-spacing: 0.5px;
}

.section-btn {
  padding: 4px;
  height: auto;

  &:hover {
    color: var(--primary-color);
  }
}

.nav-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border-radius: var(--border-radius-base);
  cursor: pointer;
  transition: all 0.2s;
  color: var(--text-color-regular);

  &:hover {
    background-color: var(--bg-color);
  }

  &.active {
    background-color: color-mix(in srgb, var(--primary-color) 10%, white);
    color: var(--primary-color);

    .nav-count {
      background-color: var(--primary-color);
      color: #fff;
    }
  }

  .el-icon {
    font-size: 18px;
    flex-shrink: 0;
  }
}

.nav-text {
  flex: 1;
  font-size: 14px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  transition: opacity 0.2s;
}

.nav-count {
  font-size: 12px;
  padding: 2px 8px;
  background-color: var(--bg-color);
  border-radius: 10px;
  color: var(--text-color-secondary);
  transition: all 0.2s;
}

.folder-list,
.type-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.tag-list {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  padding: 0 8px;
}

.tag-item {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 4px 10px;
  background-color: var(--bg-color);
  border-radius: 12px;
  cursor: pointer;
  transition: all 0.2s;
  font-size: 13px;
  color: var(--text-color-regular);

  &:hover {
    background-color: var(--border-color-lighter);
  }

  &.active {
    background-color: color-mix(in srgb, var(--primary-color) 15%, white);
    color: var(--primary-color);
  }
}

.tag-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
}

.tag-name {
  transition: opacity 0.2s;
}

.empty-hint {
  padding: 8px 12px;
  font-size: 13px;
  color: var(--text-color-placeholder);
  text-align: center;
}

.sidebar-footer {
  padding: 12px 8px;
  border-top: 1px solid var(--border-color-lighter);
  margin-top: auto;
}
</style>
