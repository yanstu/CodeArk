import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import type { Record, Folder, Tag, RecordType, FolderTreeNode } from '@/types'
import { invoke } from '@tauri-apps/api/core'
import MiniSearch from 'minisearch'

export const useRecordStore = defineStore('records', () => {
  // helper: 标准化 parentId，避免 null/undefined 混用导致树渲染失败
  const normalizeFolder = (folder: Folder): Folder => ({
    ...folder,
    parentId: folder.parentId ?? undefined,
  })

  // 状态
  const records = ref<Record[]>([])
  const folders = ref<Folder[]>([])
  const tags = ref<Tag[]>([])
  const loading = ref(false)
  const currentFolderId = ref<string | undefined>()
  const currentTagId = ref<string | undefined>()
  const currentType = ref<RecordType | 'all' | 'favorites'>('all')

  // MiniSearch 实例
  let miniSearch: MiniSearch<Record> | null = null

  // 初始化搜索引擎
  const initSearch = () => {
    miniSearch = new MiniSearch<Record>({
      fields: ['name', 'notes'], // 搜索字段
      storeFields: ['id', 'type', 'name'], // 存储字段
      searchOptions: {
        boost: { name: 2 }, // 名称权重更高
        fuzzy: 0.2,
        prefix: true,
      },
    })
    if (records.value.length > 0) {
      miniSearch.addAll(records.value)
    }
  }

  // 构建文件夹树形结构
  const folderTree = computed((): FolderTreeNode[] => {
    const buildTree = (parentId: string | undefined): FolderTreeNode[] => {
      return folders.value
        .filter(f => f.parentId === parentId)
        .sort((a, b) => a.sortOrder - b.sortOrder)
        .map(f => ({
          ...f,
          children: buildTree(f.id),
        }))
    }
    return buildTree(undefined)
  })

  // 获取文件夹及其所有子文件夹的ID列表
  const getDescendantFolderIds = (folderId: string): string[] => {
    const result: string[] = [folderId]
    const children = folders.value.filter(f => f.parentId === folderId)
    for (const child of children) {
      result.push(...getDescendantFolderIds(child.id))
    }
    return result
  }

  // 计算属性：过滤后的记录
  const filteredRecords = computed(() => {
    let result = [...records.value]

    // 按收藏过滤
    if (currentType.value === 'favorites') {
      result = result.filter(r => r.isFavorite)
    }
    // 按类型过滤
    else if (currentType.value !== 'all') {
      result = result.filter(r => r.type === currentType.value)
    }

    // 按文件夹过滤（包含子文件夹）
    if (currentFolderId.value) {
      const folderIds = getDescendantFolderIds(currentFolderId.value)
      result = result.filter(r => r.folderId && folderIds.includes(r.folderId))
    }

    // 按标签过滤
    if (currentTagId.value) {
      result = result.filter(r => r.tagIds.includes(currentTagId.value!))
    }

    // 按更新时间排序
    result.sort((a, b) => b.updatedAt - a.updatedAt)

    return result
  })

  // 搜索记录
  const searchRecords = (query: string): Record[] => {
    if (!query || !miniSearch) {
      return filteredRecords.value
    }
    const results = miniSearch.search(query)
    const ids = new Set(results.map(r => r.id))
    return filteredRecords.value.filter(r => ids.has(r.id))
  }

  // 加载所有数据
  const loadAll = async () => {
    loading.value = true
    try {
      const [recordsData, foldersData, tagsData] = await Promise.all([
        invoke<Record[]>('get_all_records'),
        invoke<Folder[]>('get_all_folders'),
        invoke<Tag[]>('get_all_tags'),
      ])
      records.value = recordsData
      folders.value = foldersData.map(normalizeFolder)
      tags.value = tagsData
      initSearch()
    } catch (error) {
      console.error('Failed to load data:', error)
    } finally {
      loading.value = false
    }
  }

  // 创建记录
  const createRecord = async (record: Omit<Record, 'id' | 'createdAt' | 'updatedAt'>): Promise<Record | null> => {
    try {
      const newRecord = await invoke<Record>('create_record', { record })
      records.value.push(newRecord)
      miniSearch?.add(newRecord)
      return newRecord
    } catch (error) {
      console.error('Failed to create record:', error)
      return null
    }
  }

  // 更新记录
  const updateRecord = async (id: string, updates: Partial<Record>): Promise<boolean> => {
    try {
      const updatedRecord = await invoke<Record>('update_record', { id, updates })
      const index = records.value.findIndex(r => r.id === id)
      if (index !== -1) {
        miniSearch?.remove(records.value[index])
        records.value[index] = updatedRecord
        miniSearch?.add(updatedRecord)
      }
      return true
    } catch (error) {
      console.error('Failed to update record:', error)
      return false
    }
  }

  // 删除记录
  const deleteRecord = async (id: string): Promise<boolean> => {
    try {
      await invoke('delete_record', { id })
      const index = records.value.findIndex(r => r.id === id)
      if (index !== -1) {
        miniSearch?.remove(records.value[index])
        records.value.splice(index, 1)
      }
      return true
    } catch (error) {
      console.error('Failed to delete record:', error)
      return false
    }
  }

  // 切换收藏
  const toggleFavorite = async (id: string): Promise<boolean> => {
    const record = records.value.find(r => r.id === id)
    if (record) {
      return updateRecord(id, { isFavorite: !record.isFavorite } as Partial<Record>)
    }
    return false
  }

  // 文件夹操作
  const createFolder = async (folder: Omit<Folder, 'id' | 'createdAt' | 'updatedAt' | 'sortOrder'>): Promise<Folder | null> => {
    try {
      const newFolder = await invoke<Folder>('create_folder', { folder })
      folders.value.push(normalizeFolder(newFolder))
      return newFolder
    } catch (error) {
      console.error('Failed to create folder:', error)
      return null
    }
  }

  const updateFolder = async (id: string, updates: Partial<Folder> & { parentId?: string | null }): Promise<boolean> => {
    try {
      const updatedFolder = await invoke<Folder>('update_folder', { id, updates })
      const index = folders.value.findIndex(f => f.id === id)
      if (index !== -1) {
        folders.value[index] = normalizeFolder(updatedFolder)
      }
      return true
    } catch (error) {
      console.error('Failed to update folder:', error)
      return false
    }
  }

  const deleteFolder = async (id: string): Promise<boolean> => {
    try {
      // 获取所有子文件夹ID
      const allFolderIds = getDescendantFolderIds(id)

      // 删除所有子文件夹（从后端删除父文件夹会级联删除子文件夹，这里只需删除一次）
      await invoke('delete_folder', { id })

      // 从本地状态中移除该文件夹及其所有子文件夹
      folders.value = folders.value.filter(f => !allFolderIds.includes(f.id))

      // 清除这些文件夹下所有记录的文件夹关联
      records.value.forEach(r => {
        if (r.folderId && allFolderIds.includes(r.folderId)) {
          r.folderId = undefined
        }
      })
      return true
    } catch (error) {
      console.error('Failed to delete folder:', error)
      return false
    }
  }

  // 更新文件夹排序
  const updateFoldersOrder = async (folderIds: string[]): Promise<boolean> => {
    try {
      await invoke('update_folders_order', { folderIds })
      // 更新本地排序
      folderIds.forEach((id, index) => {
        const folder = folders.value.find(f => f.id === id)
        if (folder) {
          folder.sortOrder = index
        }
      })
      return true
    } catch (error) {
      console.error('Failed to update folders order:', error)
      return false
    }
  }

  // 标签操作
  const createTag = async (tag: Omit<Tag, 'id' | 'createdAt' | 'sortOrder'>): Promise<Tag | null> => {
    try {
      const newTag = await invoke<Tag>('create_tag', { tag })
      tags.value.push(newTag)
      return newTag
    } catch (error) {
      console.error('Failed to create tag:', error)
      return null
    }
  }

  const updateTag = async (id: string, updates: Partial<Tag>): Promise<boolean> => {
    try {
      const updatedTag = await invoke<Tag>('update_tag', { id, updates })
      const index = tags.value.findIndex(t => t.id === id)
      if (index !== -1) {
        tags.value[index] = updatedTag
      }
      return true
    } catch (error) {
      console.error('Failed to update tag:', error)
      return false
    }
  }

  const deleteTag = async (id: string): Promise<boolean> => {
    try {
      await invoke('delete_tag', { id })
      tags.value = tags.value.filter(t => t.id !== id)
      // 清除所有记录中的该标签
      records.value.forEach(r => {
        r.tagIds = r.tagIds.filter(tid => tid !== id)
      })
      return true
    } catch (error) {
      console.error('Failed to delete tag:', error)
      return false
    }
  }

  // 更新标签排序
  const updateTagsOrder = async (tagIds: string[]): Promise<boolean> => {
    try {
      await invoke('update_tags_order', { tagIds })
      // 更新本地排序
      tagIds.forEach((id, index) => {
        const tag = tags.value.find(t => t.id === id)
        if (tag) {
          tag.sortOrder = index
        }
      })
      return true
    } catch (error) {
      console.error('Failed to update tags order:', error)
      return false
    }
  }

  // 设置过滤器
  const setFilter = (type: RecordType | 'all' | 'favorites', folderId?: string, tagId?: string) => {
    currentType.value = type
    currentFolderId.value = folderId
    currentTagId.value = tagId
  }

  // 获取单个记录
  const getRecordById = (id: string): Record | undefined => {
    return records.value.find(r => r.id === id)
  }

  return {
    records,
    folders,
    tags,
    loading,
    currentFolderId,
    currentTagId,
    currentType,
    filteredRecords,
    folderTree,
    searchRecords,
    loadAll,
    createRecord,
    updateRecord,
    deleteRecord,
    toggleFavorite,
    createFolder,
    updateFolder,
    deleteFolder,
    updateFoldersOrder,
    createTag,
    updateTag,
    deleteTag,
    updateTagsOrder,
    setFilter,
    getRecordById,
    getDescendantFolderIds,
  }
})
