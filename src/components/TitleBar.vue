<template>
  <div class="title-bar" @contextmenu.prevent @mousedown="handleDragStart">
    <!-- Logo 和标题 -->
    <div class="title-bar__left">
      <div class="logo">
        <svg viewBox="0 0 32 32" width="24" height="24">
          <path fill="currentColor" d="M16 2L4 8v16l12 6 12-6V8L16 2zm0 2.5l9 4.5v11l-9 4.5-9-4.5V9l9-4.5zM8 10.5v7l6 3v-7l-6-3zm16 0l-6 3v7l6-3v-7zM16 13l-4.5-2.25v4.5L16 17.5l4.5-2.25v-4.5L16 13z"/>
        </svg>
        <span class="title">方舟笔记</span>
      </div>
    </div>

    <!-- 搜索栏 -->
    <div class="title-bar__center" @mousedown.stop>
      <el-popover
        ref="searchPopoverRef"
        :visible="showSearchResults"
        placement="bottom"
        :width="400"
        :show-arrow="false"
        :offset="8"
        :teleported="true"
        popper-class="search-popover"
      >
        <template #reference>
          <el-input
            ref="searchInputRef"
            v-model="searchQuery"
            placeholder="全局搜索... (Ctrl+F)"
            :prefix-icon="Search"
            clearable
            class="search-input"
            @input="handleGlobalSearch"
            @focus="handleSearchFocus"
            @keydown="handleSearchKeydown"
            @clear="handleSearchClear"
          />
        </template>
        <div class="search-results" v-if="hasSearchResults" @mousedown.prevent>
          <!-- 文件夹结果 -->
          <div v-if="searchFolders.length > 0" class="search-section">
            <div class="search-section-title">文件夹</div>
            <div
              v-for="folder in searchFolders"
              :key="folder.id"
              class="search-item"
              :class="{ 'is-selected': selectedIndex === getItemIndex('folder', folder.id) }"
              @click="handleSelectFolder(folder)"
              @mouseenter="selectedIndex = getItemIndex('folder', folder.id)"
            >
              <el-icon :style="{ color: folder.color }"><Folder /></el-icon>
              <span>{{ folder.name }}</span>
            </div>
          </div>
          <!-- 标签结果 -->
          <div v-if="searchTags.length > 0" class="search-section">
            <div class="search-section-title">标签</div>
            <div
              v-for="tag in searchTags"
              :key="tag.id"
              class="search-item"
              :class="{ 'is-selected': selectedIndex === getItemIndex('tag', tag.id) }"
              @click="handleSelectTag(tag)"
              @mouseenter="selectedIndex = getItemIndex('tag', tag.id)"
            >
              <span class="tag-dot" :style="{ backgroundColor: tag.color }"></span>
              <span>{{ tag.name }}</span>
            </div>
          </div>
          <!-- 记录结果 -->
          <div v-if="searchRecordsResult.length > 0" class="search-section">
            <div class="search-section-title">记录</div>
            <div
              v-for="result in searchRecordsResult"
              :key="result.record.id"
              class="search-item"
              :class="{ 'is-selected': selectedIndex === getItemIndex('record', result.record.id) }"
              @click="handleSelectRecord(result.record)"
              @mouseenter="selectedIndex = getItemIndex('record', result.record.id)"
            >
              <el-icon><Document /></el-icon>
              <span>{{ result.record.name }}</span>
              <span v-if="result.matchedField" class="search-item-match">匹配: {{ result.matchedField }}</span>
              <span class="search-item-type">{{ getRecordTypeName(result.record.type) }}</span>
            </div>
          </div>
        </div>
        <div v-else-if="searchQuery" class="search-empty">
          未找到匹配结果
        </div>
      </el-popover>
    </div>

    <!-- 窗口控制按钮 -->
    <div class="title-bar__right" @mousedown.stop>
      <el-tooltip content="最小化" placement="bottom" :show-after="500">
        <button class="window-btn" @click="minimizeWindow">
          <el-icon><Minus /></el-icon>
        </button>
      </el-tooltip>
      <el-tooltip :content="isMaximized ? '还原' : '最大化'" placement="bottom" :show-after="500">
        <button class="window-btn" @click="toggleMaximize">
          <el-icon>
            <FullScreen v-if="!isMaximized" />
            <CopyDocument v-else />
          </el-icon>
        </button>
      </el-tooltip>
      <el-tooltip :content="isPinned ? '取消置顶' : '置顶窗口'" placement="bottom" :show-after="500">
        <button class="window-btn pin-btn" :class="{ 'is-pinned': isPinned }" @click="togglePin">
          <el-icon><Top /></el-icon>
        </button>
      </el-tooltip>
      <el-tooltip content="隐藏到托盘" placement="bottom" :show-after="500">
        <button class="window-btn close-btn" @click="closeWindow">
          <el-icon><Close /></el-icon>
        </button>
      </el-tooltip>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { useRouter } from 'vue-router'
import { Search, Minus, FullScreen, CopyDocument, Top, Close, Folder, Document } from '@element-plus/icons-vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { useRecordStore } from '@/stores/records'
import { RECORD_TYPE_CONFIG, type Record, type Folder as FolderType, type Tag } from '@/types'

const router = useRouter()
const recordStore = useRecordStore()
const appWindow = getCurrentWindow()

const searchQuery = ref('')
const isMaximized = ref(false)
const isPinned = ref(false)
const showSearchResults = ref(false)
const selectedIndex = ref(0)
const searchInputRef = ref()
const searchPopoverRef = ref()

// 搜索结果
const searchFolders = ref<FolderType[]>([])
const searchTags = ref<Tag[]>([])
const searchRecordsResult = ref<{ record: Record; matchedField?: string }[]>([])

// 计算是否有搜索结果
const hasSearchResults = computed(() => {
  return searchFolders.value.length > 0 || searchTags.value.length > 0 || searchRecordsResult.value.length > 0
})

// 获取所有搜索结果项
const allSearchItems = computed(() => {
  const items: { type: 'folder' | 'tag' | 'record'; id: string }[] = []
  searchFolders.value.forEach(f => items.push({ type: 'folder', id: f.id }))
  searchTags.value.forEach(t => items.push({ type: 'tag', id: t.id }))
  searchRecordsResult.value.forEach(r => items.push({ type: 'record', id: r.record.id }))
  return items
})

// 获取项目索引
const getItemIndex = (type: 'folder' | 'tag' | 'record', id: string) => {
  return allSearchItems.value.findIndex(item => item.type === type && item.id === id)
}

// 获取记录类型名称
const getRecordTypeName = (type: string) => {
  return RECORD_TYPE_CONFIG[type as keyof typeof RECORD_TYPE_CONFIG]?.name || type
}

// 搜索记录数据字段
const searchInRecordData = (data: unknown, query: string): string | undefined => {
  if (!data || typeof data !== 'object') return undefined

  for (const [key, value] of Object.entries(data)) {
    if (value === null || value === undefined) continue

    if (typeof value === 'string' && value.toLowerCase().includes(query)) {
      return key
    }
    if (typeof value === 'number' && String(value).includes(query)) {
      return key
    }
    // 处理数组（如环境变量的 variables）
    if (Array.isArray(value)) {
      for (const item of value) {
        if (typeof item === 'object' && item !== null) {
          for (const v of Object.values(item)) {
            if (typeof v === 'string' && v.toLowerCase().includes(query)) {
              return key
            }
          }
        }
      }
    }
  }
  return undefined
}

// 全局搜索处理
const handleGlobalSearch = (value: string) => {
  const query = value.toLowerCase().trim()
  if (!query) {
    searchFolders.value = []
    searchTags.value = []
    searchRecordsResult.value = []
    showSearchResults.value = false
    return
  }

  // 搜索文件夹
  searchFolders.value = recordStore.folders.filter(f =>
    f.name.toLowerCase().includes(query)
  ).slice(0, 5)

  // 搜索标签
  searchTags.value = recordStore.tags.filter(t =>
    t.name.toLowerCase().includes(query)
  ).slice(0, 5)

  // 搜索记录 - 包括名称、备注和数据字段
  const recordResults: { record: Record; matchedField?: string }[] = []

  for (const r of recordStore.records) {
    // 先检查名称
    if (r.name.toLowerCase().includes(query)) {
      recordResults.push({ record: r })
      continue
    }
    // 再检查备注
    if (r.notes && r.notes.toLowerCase().includes(query)) {
      recordResults.push({ record: r, matchedField: '备注' })
      continue
    }
    // 最后检查数据字段
    const matchedField = searchInRecordData(r.data, query)
    if (matchedField) {
      recordResults.push({ record: r, matchedField })
    }
  }

  searchRecordsResult.value = recordResults.slice(0, 10)

  selectedIndex.value = 0
  showSearchResults.value = true
}

// 搜索框获取焦点
const handleSearchFocus = () => {
  if (searchQuery.value) {
    showSearchResults.value = true
  }
}

// 处理键盘导航
const handleSearchKeydown = (e: Event | KeyboardEvent) => {
  if (!showSearchResults.value) return
  if (!(e instanceof KeyboardEvent)) return

  const totalItems = allSearchItems.value.length
  if (totalItems === 0) return

  switch (e.key) {
    case 'ArrowDown':
      e.preventDefault()
      selectedIndex.value = (selectedIndex.value + 1) % totalItems
      break
    case 'ArrowUp':
      e.preventDefault()
      selectedIndex.value = (selectedIndex.value - 1 + totalItems) % totalItems
      break
    case 'Enter':
      e.preventDefault()
      handleSelectByIndex(selectedIndex.value)
      break
    case 'Escape':
      showSearchResults.value = false
      searchQuery.value = ''
      break
  }
}

// 根据索引选择项目
const handleSelectByIndex = (index: number) => {
  const item = allSearchItems.value[index]
  if (!item) return

  if (item.type === 'folder') {
    const folder = searchFolders.value.find(f => f.id === item.id)
    if (folder) handleSelectFolder(folder)
  } else if (item.type === 'tag') {
    const tag = searchTags.value.find(t => t.id === item.id)
    if (tag) handleSelectTag(tag)
  } else if (item.type === 'record') {
    const result = searchRecordsResult.value.find(r => r.record.id === item.id)
    if (result) handleSelectRecord(result.record)
  }
}

// 选择文件夹
const handleSelectFolder = (folder: FolderType) => {
  showSearchResults.value = false
  searchQuery.value = ''
  recordStore.setFilter('all', folder.id, undefined)
  router.push('/records/all')
}

// 选择标签
const handleSelectTag = (tag: Tag) => {
  showSearchResults.value = false
  searchQuery.value = ''
  recordStore.setFilter('all', undefined, tag.id)
  router.push('/records/all')
}

// 选择记录
const handleSelectRecord = (record: Record) => {
  showSearchResults.value = false
  searchQuery.value = ''
  // 导航到记录详情页
  router.push(`/record/${record.id}`)
}

// 清空搜索
const handleSearchClear = () => {
  searchQuery.value = ''
  searchFolders.value = []
  searchTags.value = []
  searchRecordsResult.value = []
  showSearchResults.value = false
}

// 点击外部关闭搜索结果
const handleClickOutside = (e: MouseEvent) => {
  if (!showSearchResults.value) return

  const target = e.target as HTMLElement
  // 检查是否点击在搜索输入框内
  const searchInput = searchInputRef.value?.$el || searchInputRef.value
  if (searchInput && searchInput.contains(target)) return

  // 检查是否点击在搜索结果弹窗内
  const popover = document.querySelector('.search-popover')
  if (popover && popover.contains(target)) return

  // 点击在外部，关闭搜索结果
  showSearchResults.value = false
}

// 聚焦搜索框（供外部调用）
const focusSearch = () => {
  searchInputRef.value?.focus()
}

// 开始拖拽窗口 - 只在左键按下时触发
const handleDragStart = async (e: MouseEvent) => {
  // 只响应左键
  if (e.button !== 0) return

  try {
    await appWindow.startDragging()
  } catch (error) {
    console.error('Failed to start dragging:', error)
  }
}

// 窗口操作
const minimizeWindow = async () => {
  try {
    await appWindow.minimize()
  } catch (error) {
    console.error('Failed to minimize window:', error)
  }
}

const toggleMaximize = async () => {
  try {
    if (isMaximized.value) {
      await appWindow.unmaximize()
    } else {
      await appWindow.maximize()
    }
    isMaximized.value = !isMaximized.value
  } catch (error) {
    console.error('Failed to toggle maximize:', error)
  }
}

const togglePin = async () => {
  try {
    isPinned.value = !isPinned.value
    await appWindow.setAlwaysOnTop(isPinned.value)
  } catch (error) {
    console.error('Failed to toggle pin:', error)
    isPinned.value = !isPinned.value // 回滚状态
  }
}

const closeWindow = async () => {
  try {
    // 隐藏窗口到系统托盘，而不是关闭
    await appWindow.hide()
  } catch (error) {
    console.error('Failed to hide window:', error)
  }
}

// 监听窗口状态变化
let unlistenResize: (() => void) | undefined

onMounted(async () => {
  // 添加点击外部关闭搜索结果的监听
  document.addEventListener('mousedown', handleClickOutside)

  try {
    isMaximized.value = await appWindow.isMaximized()
    unlistenResize = await appWindow.onResized(async () => {
      isMaximized.value = await appWindow.isMaximized()
    })
  } catch (error) {
    console.error('Failed to setup window listeners:', error)
  }
})

onUnmounted(() => {
  document.removeEventListener('mousedown', handleClickOutside)
  unlistenResize?.()
})

// 暴露方法供外部调用
defineExpose({
  focusSearch,
})
</script>

<style lang="scss" scoped>
.title-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: var(--titlebar-height);
  background-color: var(--bg-color-overlay);
  border-bottom: 1px solid var(--border-color-lighter);
  padding: 0 8px;
  flex-shrink: 0;
  cursor: default;

  &__left {
    display: flex;
    align-items: center;
    width: 200px;
  }

  &__center {
    flex: 1;
    display: flex;
    justify-content: center;
    max-width: 500px;
    padding: 0 20px;
  }

  &__right {
    display: flex;
    align-items: center;
    gap: 2px;
  }
}

.logo {
  display: flex;
  align-items: center;
  gap: 8px;
  color: var(--primary-color);
  font-weight: 600;

  svg {
    transition: transform 0.3s ease;
  }

  &:hover svg {
    transform: rotate(10deg);
  }

  .title {
    font-size: 15px;
    background: linear-gradient(135deg, var(--primary-color), #67C23A);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }
}

.search-input {
  width: 100%;

  :deep(.el-input__wrapper) {
    background-color: var(--bg-color);
    border: 1px solid transparent;
    border-radius: 8px;
    padding: 0 14px;
    height: 32px;
    transition: all 0.2s ease;
    box-shadow: none;

    &:hover {
      background-color: var(--bg-color-overlay);
      border-color: var(--border-color-light);
    }

    &.is-focus {
      background-color: var(--bg-color-overlay);
      border-color: var(--primary-color);
      box-shadow: 0 0 0 2px rgba(64, 158, 255, 0.15);
    }
  }

  :deep(.el-input__inner) {
    font-size: 13px;
    height: 30px;
    line-height: 30px;

    &::placeholder {
      color: var(--text-color-placeholder);
    }
  }

  :deep(.el-input__prefix) {
    color: var(--text-color-secondary);
  }
}

.window-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border: none;
  background: transparent;
  color: var(--text-color-secondary);
  border-radius: var(--border-radius-small);
  cursor: pointer;
  transition: all 0.2s;

  &:hover {
    background-color: var(--bg-color);
    color: var(--text-color-primary);
  }

  &.close-btn:hover {
    background-color: #F56C6C;
    color: #fff;
  }

  &.pin-btn.is-pinned {
    color: var(--primary-color);
    background-color: color-mix(in srgb, var(--primary-color) 10%, white);
  }
}

// 搜索结果样式
.search-results {
  max-height: 400px;
  overflow-y: auto;
}

.search-section {
  &:not(:last-child) {
    margin-bottom: 12px;
    padding-bottom: 12px;
    border-bottom: 1px solid var(--border-color-lighter);
  }
}

.search-section-title {
  font-size: 12px;
  color: var(--text-color-secondary);
  margin-bottom: 8px;
  font-weight: 500;
}

.search-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 12px;
  border-radius: var(--border-radius-base);
  cursor: pointer;
  transition: background-color 0.2s;

  &:hover,
  &.is-selected {
    background-color: var(--bg-color);
  }

  .el-icon {
    font-size: 16px;
    flex-shrink: 0;
  }

  span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
}

.search-item-type {
  font-size: 12px;
  color: var(--text-color-placeholder);
  flex: 0 0 auto !important;
}

.search-item-match {
  font-size: 11px;
  color: var(--primary-color);
  background: color-mix(in srgb, var(--primary-color) 10%, transparent);
  padding: 2px 6px;
  border-radius: 4px;
  flex: 0 0 auto !important;
}

.tag-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  flex-shrink: 0;
}

.search-empty {
  padding: 20px;
  text-align: center;
  color: var(--text-color-placeholder);
  font-size: 13px;
}
</style>
