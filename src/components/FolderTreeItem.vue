<template>
  <div class="folder-tree-item">
    <div
      class="folder-item"
      :class="{ active: activeFolderId === folder.id }"
      :style="{ paddingLeft: `${12 + level * 16}px` }"
      @click="$emit('click', folder.id)"
      @contextmenu.prevent="$emit('contextmenu', $event, folder)"
      @dragenter.prevent="expanded = true"
    >
      <el-icon
        v-if="folder.children.length > 0"
        class="expand-icon"
        :class="{ expanded }"
        @click.stop="expanded = !expanded"
      >
        <ArrowRight />
      </el-icon>
      <span v-else class="expand-placeholder"></span>
      <el-icon class="folder-icon" :style="{ color: folder.color }">
        <Folder />
      </el-icon>
      <span class="folder-name">{{ folder.name }}</span>
      <span class="folder-count">{{ getFolderCount(folder.id) }}</span>
    </div>

    <div v-if="expanded" class="folder-children" :class="{ empty: folder.children.length === 0 }">
      <Container
        group-name="folders"
        orientation="vertical"
        behaviour="move"
        drag-class="folder-drag-item"
        drop-class="drag-ghost"
        :drop-placeholder="{ className: 'folder-drop-placeholder', animationDuration: 180 }"
        :animation-duration="220"
        :get-child-payload="(index: number) => folder.children[index]"
        :remove-on-drop-out="false"
        @drop="(e: DropResult<FolderTreeNode>) => $emit('drop', e, folder.id)"
      >
        <Draggable v-for="child in folder.children" :key="child.id">
          <FolderTreeItem
            :folder="child"
            :level="level + 1"
            :active-folder-id="activeFolderId"
            @click="$emit('click', $event)"
            @contextmenu="$emit('contextmenu', $event, child)"
            @drop="(...args) => $emit('drop', ...args)"
          />
        </Draggable>
      </Container>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { ArrowRight, Folder } from '@element-plus/icons-vue'
import { Container, Draggable } from 'vue3-smooth-dnd'
import type { DropResult } from 'vue3-smooth-dnd'
import type { FolderTreeNode } from '@/types'
import { useRecordStore } from '@/stores/records'

defineProps<{
  folder: FolderTreeNode
  level: number
  activeFolderId?: string
}>()

defineEmits<{
  (e: 'click', folderId: string): void
  (e: 'contextmenu', event: MouseEvent, folder: FolderTreeNode): void
  (e: 'drop', event: any, parentId?: string): void
}>()

const recordStore = useRecordStore()
const expanded = ref(true)

// 获取文件夹及其子文件夹下的记录总数
const getFolderCount = (folderId: string): number => {
  const folderIds = recordStore.getDescendantFolderIds(folderId)
  return recordStore.records.filter(r => r.folderId && folderIds.includes(r.folderId)).length
}
</script>

<style lang="scss" scoped>
.folder-tree-item {
  user-select: none;
}

.folder-item {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 12px;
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

    .folder-count {
      background-color: var(--primary-color);
      color: #fff;
    }
  }
}

.expand-icon {
  font-size: 12px;
  color: var(--text-color-secondary);
  transition: transform 0.2s;
  flex-shrink: 0;
  cursor: pointer;

  &.expanded {
    transform: rotate(90deg);
  }

  &:hover {
    color: var(--primary-color);
  }
}

.expand-placeholder {
  width: 12px;
  flex-shrink: 0;
}

.folder-icon {
  font-size: 16px;
  flex-shrink: 0;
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
}

.folder-children {
  margin-left: 16px;
  padding-left: 8px;
  border-left: 1px dashed var(--border-color-lighter);
  min-height: 8px;
}

.folder-children.empty {
  min-height: 6px;
  padding-top: 2px;
}

.folder-children.empty :deep(.smooth-dnd-container) {
  min-height: 6px;
}

.folder-drop-placeholder {
  padding: 6px 10px;
  font-size: 12px;
  color: var(--text-color-placeholder);
  border: 1px dashed var(--border-color-lighter);
  border-radius: var(--border-radius-base);
  background-color: var(--bg-color);
}
</style>
