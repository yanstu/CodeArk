<template>
  <aside class="sidebar" :class="{ 'is-collapsed': appStore.sidebarCollapsed }">
    <!-- 快捷操作 -->
    <div class="sidebar-section quick-actions">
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
    <div class="sidebar-section folder-section">
      <div class="section-header">
        <span class="section-title">文件夹</span>
        <el-button text size="small" class="section-btn" @click="openCreateFolderDialog()">
          <el-icon><Plus /></el-icon>
        </el-button>
      </div>
      <div class="folder-tree">
        <Container
          class="folder-root-container"
          group-name="folders"
          orientation="vertical"
          behaviour="move"
          :should-accept-drop="() => true"
          :get-child-payload="(index: number) => folderTreeData[index]"
          drag-class="folder-drag-item"
          drop-class="drag-ghost"
          :drop-placeholder="{ className: 'drop-placeholder', animationDuration: 150 }"
          :animation-duration="220"
          :remove-on-drop-out="false"
          @drop="(e: DropResult<FolderTreeNode>) => handleFolderDrop(e, undefined)"
        >
          <Draggable v-for="folder in folderTreeData" :key="folder.id">
            <FolderTreeItem
              :folder="folder"
              :level="0"
              :active-folder-id="recordStore.currentFolderId"
              @click="handleFolderClick"
              @contextmenu="handleFolderContextMenu"
              @drop="handleFolderDrop"
            />
          </Draggable>
        </Container>
        <div v-if="folderTreeData.length === 0" class="empty-hint">暂无文件夹</div>
      </div>
    </div>

    <!-- 标签 -->
    <div class="sidebar-section tags-section">
      <div class="section-header">
        <span class="section-title">标签</span>
        <el-button text size="small" class="section-btn" @click="showTagDialog = true">
          <el-icon><Plus /></el-icon>
        </el-button>
      </div>
      <div class="tag-list">
        <Container
          group-name="tags"
          orientation="horizontal"
          behaviour="move"
          :drop-placeholder="{ className: 'tag-drop-placeholder', animationDuration: 300, showOnTop: true }"
          :remove-on-drop-out="false"
          drag-class="tag-drag-item"
          drop-class="drag-ghost"
          :animation-duration="300"
          :get-child-payload="(index: number) => draggableTags[index]"
          @drop="(e: DropResult<Tag>) => handleTagDrop(e)"
        >
          <Draggable v-for="tag in draggableTags" :key="tag.id">
            <div
              class="tag-item"
              :class="{ active: isTagActive(tag.id) }"
              @click="handleTagClick(tag.id)"
              @contextmenu.prevent="handleTagContextMenu($event, tag)"
            >
              <span class="tag-dot" :style="{ backgroundColor: tag.color }"></span>
              <span class="tag-name">{{ tag.name }}</span>
            </div>
          </Draggable>
        </Container>
        <div v-if="draggableTags.length === 0" class="empty-hint">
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
        <Container
          group-name="types"
          orientation="vertical"
          behaviour="move"
          drag-class="type-drag-item"
          drop-class="drag-ghost"
          :drop-placeholder="{ className: 'drop-placeholder', animationDuration: 150 }"
          :animation-duration="200"
          :get-child-payload="(index: number) => draggableTypes[index]"
          @drop="(e: DropResult<RecordTypeConfig>) => handleTypeDrop(e)"
        >
          <Draggable v-for="config in draggableTypes" :key="config.type">
            <div
              class="nav-item draggable-item"
              :class="{ active: isTypeActive(config.type) }"
              @click="handleFilter(config.type)"
            >
              <el-icon :style="{ color: config.color }">
                <component :is="config.icon" />
              </el-icon>
              <span class="nav-text">{{ config.name }}</span>
              <span class="nav-count">{{ getTypeCount(config.type) }}</span>
            </div>
          </Draggable>
        </Container>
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
        <el-form-item label="父文件夹">
          <el-tree-select
            v-model="folderForm.parentId"
            :data="parentFolderOptions"
            :props="{ label: 'name', value: 'id', children: 'children' }"
            placeholder="选择父文件夹（可选）"
            clearable
            check-strictly
            :render-after-expand="false"
            style="width: 100%"
          />
        </el-form-item>
        <el-form-item label="颜色">
          <el-color-picker v-model="folderForm.color" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showFolderDialog = false">取消</el-button>
        <el-button v-if="editingFolder" type="danger" plain @click="handleDeleteFolder">删除</el-button>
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
        <el-button v-if="editingTag" type="danger" plain @click="handleDeleteTag">删除</el-button>
        <el-button type="primary" @click="handleSaveTag">保存</el-button>
      </template>
    </el-dialog>
  </aside>
</template>

<script setup lang="ts">
import { ref, computed, reactive, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  Grid, Star, Plus, Setting
} from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { useAppStore } from '@/stores/app'
import { useRecordStore } from '@/stores/records'
import { RecordType, RECORD_TYPE_CONFIG, type Folder as FolderType, type Tag, type FolderTreeNode, type RecordTypeConfig } from '@/types'
import { Container, Draggable } from 'vue3-smooth-dnd'
import FolderTreeItem from './FolderTreeItem.vue'

const router = useRouter()
const appStore = useAppStore()
const recordStore = useRecordStore()

// 计算属性
const favoriteCount = computed(() => recordStore.records.filter(r => r.isFavorite).length)

// 文件夹树数据（Element Plus Tree）
const folderTreeData = ref<FolderTreeNode[]>([])
const syncingFolders = ref(false)

// 可拖拽的标签列表（用于本地排序）
const draggableTags = ref<Tag[]>([])

// 可拖拽的类型列表（用于本地排序）
const draggableTypes = ref<RecordTypeConfig[]>([])

// 深拷贝构建树，避免直接修改 store
const cloneTree = (nodes: FolderTreeNode[]): FolderTreeNode[] =>
  nodes.map(node => ({
    ...node,
    children: node.children ? cloneTree(node.children) : [],
  }))

// 初始化文件夹树
const initFolders = () => {
  folderTreeData.value = cloneTree(recordStore.folderTree)
}

// 初始化标签列表
const initTags = () => {
  draggableTags.value = [...recordStore.tags].sort((a, b) => a.sortOrder - b.sortOrder)
}

// 初始化类型顺序
const initTypeOrder = () => {
  const savedOrder = appStore.typeOrder
  const allTypes = Object.values(RECORD_TYPE_CONFIG)

  if (savedOrder && savedOrder.length > 0) {
    // 按保存的顺序排列
    const orderedTypes: RecordTypeConfig[] = []
    for (const type of savedOrder) {
      const config = allTypes.find(c => c.type === type)
      if (config) orderedTypes.push(config)
    }
    // 添加可能新增的类型
    for (const config of allTypes) {
      if (!orderedTypes.find(c => c.type === config.type)) {
        orderedTypes.push(config)
      }
    }
    draggableTypes.value = orderedTypes
  } else {
    draggableTypes.value = [...allTypes]
  }
}

// 初始化所有列表
initFolders()
initTags()
initTypeOrder()

// 监听 store 变化并重新初始化
watch(() => recordStore.folderTree, () => {
  if (syncingFolders.value) return
  initFolders()
}, { deep: true })

watch(() => recordStore.tags, () => {
  initTags()
}, { deep: true })

// 父文件夹选项（排除当前编辑的文件夹及其子文件夹）
const parentFolderOptions = computed(() => {
  const buildOptions = (nodes: FolderTreeNode[]): FolderTreeNode[] => {
    return nodes
      .filter(node => {
        // 编辑时排除自己及其子文件夹
        if (editingFolder.value) {
          const excludeIds = recordStore.getDescendantFolderIds(editingFolder.value.id)
          return !excludeIds.includes(node.id)
        }
        return true
      })
      .map(node => ({
        ...node,
        children: buildOptions(node.children)
      }))
  }
  return buildOptions(recordStore.folderTree)
})

// 判断当前选中状态
const isAllActive = computed(() =>
  recordStore.currentType === 'all' && !recordStore.currentFolderId && !recordStore.currentTagId
)

const isFavoritesActive = computed(() =>
  recordStore.currentType === 'favorites' && !recordStore.currentFolderId && !recordStore.currentTagId
)

const isTypeActive = (type: RecordType) => {
  return recordStore.currentType === type && !recordStore.currentFolderId && !recordStore.currentTagId
}

const isTagActive = (tagId: string) => {
  return recordStore.currentTagId === tagId
}

const getTypeCount = (type: RecordType) => {
  return recordStore.records.filter(r => r.type === type).length
}


// Smooth DnD DropResult 类型
type DropResult<T> = {
  removedIndex: number | null
  addedIndex: number | null
  payload?: T
}

const detachNode = (nodes: FolderTreeNode[], id: string): FolderTreeNode | null => {
  for (let i = 0; i < nodes.length; i++) {
    const node = nodes[i]
    if (node.id === id) {
      nodes.splice(i, 1)
      return node
    }
    if (node.children?.length) {
      const found = detachNode(node.children, id)
      if (found) return found
    }
  }
  return null
}

const findChildrenArray = (nodes: FolderTreeNode[], parentId?: string): FolderTreeNode[] | null => {
  if (!parentId) return nodes
  for (const node of nodes) {
    if (node.id === parentId) return node.children
    if (node.children?.length) {
      const res = findChildrenArray(node.children, parentId)
      if (res) return res
    }
  }
  return null
}

const collectDescendantIds = (node: FolderTreeNode, acc: Set<string>) => {
  acc.add(node.id)
  for (const child of node.children || []) collectDescendantIds(child, acc)
}

const flattenTree = (nodes: FolderTreeNode[], parentId?: string, acc: { id: string; parentId?: string }[] = []) => {
  for (const n of nodes) {
    acc.push({ id: n.id, parentId })
    if (n.children?.length) flattenTree(n.children, n.id, acc)
  }
  return acc
}

const persistFolders = async (tree: FolderTreeNode[]) => {
  const flat = flattenTree(tree)

  // 先本地同步 parentId 和 sortOrder，避免 UI 回跳
  flat.forEach(({ id, parentId }, index) => {
    const folder = recordStore.folders.find(f => f.id === id)
    if (folder) {
      folder.parentId = parentId ?? undefined
      folder.sortOrder = index
    }
  })

  // 更新父级
  for (const { id, parentId } of flat) {
    const folder = recordStore.folders.find(f => f.id === id)
    const currentParent = folder?.parentId ?? null
    const newParent: string | undefined = parentId ?? undefined
    if (currentParent !== newParent) {
      await recordStore.updateFolder(id, { parentId: newParent })
    }
  }

  // 更新排序（全量 DFS 顺序）
  await recordStore.updateFoldersOrder(flat.map(f => f.id))
}

const handleFolderDrop = async (dropResult: DropResult<FolderTreeNode>, parentId?: string) => {
  const { removedIndex, addedIndex, payload } = dropResult
  if (removedIndex == null && addedIndex == null) return
  if (addedIndex == null) return

  const tree = cloneTree(folderTreeData.value)
  const movedId = payload?.id ?? (typeof dropResult === 'object' ? (dropResult as any).payload?.id : undefined)
  if (!movedId) {
    initFolders()
    return
  }

  // 若放置点为空，默认插入末尾
  const targetChildren = findChildrenArray(tree, parentId)
  if (!targetChildren) {
    initFolders()
    return
  }
  const insertIndex = addedIndex ?? targetChildren.length

  const node = detachNode(tree, movedId)
  if (!node) {
    initFolders()
    return
  }

  // 防止拖入自身子孙
  if (parentId) {
    const descendants = new Set<string>()
    collectDescendantIds(node, descendants)
    if (descendants.has(parentId)) {
      initFolders()
      return
    }
  }

  targetChildren.splice(insertIndex, 0, node)

  folderTreeData.value = tree
  syncingFolders.value = true
  try {
    await persistFolders(tree)
  } finally {
    syncingFolders.value = false
  }
}

const handleTagDrop = async ({ removedIndex, addedIndex }: DropResult<Tag>) => {
  if (removedIndex == null && addedIndex == null) return
  if (removedIndex == null || addedIndex == null) return
  const list = [...draggableTags.value]
  const [moved] = list.splice(removedIndex, 1)
  list.splice(addedIndex, 0, moved)
  draggableTags.value = list
  await recordStore.updateTagsOrder(list.map(t => t.id))
}

const handleTypeDrop = ({ removedIndex, addedIndex }: DropResult<RecordTypeConfig>) => {
  if (removedIndex == null && addedIndex == null) return
  if (removedIndex == null || addedIndex == null) return
  const list = [...draggableTypes.value]
  const [moved] = list.splice(removedIndex, 1)
  list.splice(addedIndex, 0, moved)
  draggableTypes.value = list
  appStore.setTypeOrder(list.map(t => t.type))
}

// 过滤处理
const handleFilter = (type: RecordType | 'all' | 'favorites') => {
  recordStore.setFilter(type, undefined, undefined)
  router.push(`/records/${type}`)
}

const handleFolderClick = (folderId: string) => {
  if (recordStore.currentFolderId === folderId) {
    recordStore.setFilter('all', undefined, undefined)
  } else {
    recordStore.setFilter('all', folderId, undefined)
  }
  router.push('/records/all')
}

const handleTagClick = (tagId: string) => {
  if (recordStore.currentTagId === tagId) {
    recordStore.setFilter(recordStore.currentType, recordStore.currentFolderId, undefined)
  } else {
    recordStore.setFilter(recordStore.currentType, recordStore.currentFolderId, tagId)
  }
}

// 文件夹管理
const showFolderDialog = ref(false)
const editingFolder = ref<FolderType | null>(null)
const folderForm = reactive({
  name: '',
  parentId: undefined as string | undefined,
  color: '#409EFF',
})

const openCreateFolderDialog = (parentId?: string) => {
  editingFolder.value = null
  folderForm.name = ''
  folderForm.parentId = parentId
  folderForm.color = '#409EFF'
  showFolderDialog.value = true
}

const handleFolderContextMenu = (_event: MouseEvent, folder: FolderType) => {
  editingFolder.value = folder
  folderForm.name = folder.name
  folderForm.parentId = folder.parentId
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
      parentId: folderForm.parentId,
      color: folderForm.color,
    })
  } else {
    await recordStore.createFolder({
      name: folderForm.name,
      parentId: folderForm.parentId,
      color: folderForm.color,
    })
  }

  showFolderDialog.value = false
  editingFolder.value = null
  folderForm.name = ''
  folderForm.parentId = undefined
  folderForm.color = '#409EFF'
}

const handleDeleteFolder = async () => {
  if (!editingFolder.value) return

  const descendantIds = recordStore.getDescendantFolderIds(editingFolder.value.id)
  const recordCount = recordStore.records.filter(
    r => r.folderId && descendantIds.includes(r.folderId)
  ).length

  if (recordCount > 0) {
    try {
      await ElMessageBox.confirm(
        `该文件夹及子文件夹下有 ${recordCount} 条记录。\n删除后子文件夹会一并删除，记录将移动到“未分类”。是否继续？`,
        '确认删除',
        {
          confirmButtonText: '继续删除',
          cancelButtonText: '取消',
          type: 'warning',
        }
      )
    } catch {
      return
    }
  }

  const success = await recordStore.deleteFolder(editingFolder.value.id)
  if (success) {
    await recordStore.loadAll()
    initFolders()
    showFolderDialog.value = false
    editingFolder.value = null
    ElMessage.success('文件夹已删除')
  } else {
    ElMessage.error('删除失败，请重试')
  }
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

const handleDeleteTag = async () => {
  if (!editingTag.value) return

  const recordCount = recordStore.records.filter(
    r => r.tagIds.includes(editingTag.value!.id)
  ).length

  if (recordCount > 0) {
    try {
      await ElMessageBox.confirm(
        `该标签下有 ${recordCount} 条记录。\n删除后这些记录中的该标签将被清除，记录本身不会被删除。是否继续？`,
        '确认删除',
        {
          confirmButtonText: '继续删除',
          cancelButtonText: '取消',
          type: 'warning',
        }
      )
    } catch {
      return
    }
  }

  const success = await recordStore.deleteTag(editingTag.value.id)
  if (success) {
    showTagDialog.value = false
    editingTag.value = null
    ElMessage.success('标签已删除')
  } else {
    ElMessage.error('删除失败，请重试')
  }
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

  &.folder-section {
    max-height: 38vh;
    overflow-y: auto;
    overflow-x: hidden;
  }

  &.tags-section {
    max-height: 22vh;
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
  cursor: grab;
  transition: all 0.2s;
  color: var(--text-color-regular);

  &:active {
    cursor: grabbing;
  }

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

.folder-section .folder-tree {
  max-height: 42vh;
  overflow-y: auto;
  padding-right: 4px;
  min-height: 100px;
}

.folder-root-container {
  min-height: 120px;
}

.folder-name {
  flex: 1;
  font-size: 14px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.folder-count {
  font-size: 12px;
  padding: 2px 8px;
  background-color: var(--bg-color);
  border-radius: 10px;
  color: var(--text-color-secondary);
  transition: all 0.2s;
  flex-shrink: 0;
}

.quick-actions {
  .nav-item {
    margin-bottom: 4px;

    &:last-child {
      margin-bottom: 0;
    }
  }
}

.tag-list {
  padding: 6px 8px;
  overflow: hidden;
  box-sizing: border-box;
}

.tag-list :deep(.smooth-dnd-container) {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 10px;
  width: 100%;
  align-items: flex-start;
  align-content: flex-start;
  box-sizing: border-box;
}

.tag-list :deep(.smooth-dnd-draggable-wrapper) {
  display: inline-flex !important;
  width: auto !important;
  max-width: 100% !important;
  flex: 0 1 auto !important;
  box-sizing: border-box;
}

.tag-item {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 10px;
  background-color: var(--bg-color);
  border-radius: 14px;
  cursor: grab;
  transition: all 0.2s;
  font-size: 13px;
  color: var(--text-color-regular);
  max-width: 100%;
  box-sizing: border-box;
  border: 1px solid var(--border-color-lighter);
  width: auto;
  overflow: hidden;
  flex: 0 0 auto;

  &:active {
    cursor: grabbing;
  }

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
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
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

.drag-chosen {
  background-color: var(--bg-color);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
  cursor: grabbing !important;
}

.drop-placeholder {
  height: 36px;
  border: 1px dashed var(--primary-color);
  border-radius: var(--border-radius-base);
  background: color-mix(in srgb, var(--primary-color) 8%, transparent);
}

.tag-drop-placeholder {
  height: 34px;
  display: inline-flex;
  align-items: center;
  padding: 0 10px;
  border: 1px dashed var(--primary-color);
  border-radius: 12px;
  background: color-mix(in srgb, var(--primary-color) 8%, transparent);
  box-sizing: border-box;
}
</style>
