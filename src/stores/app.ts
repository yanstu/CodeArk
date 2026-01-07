import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { AppSettings, UpdateCheckResult, RecordType } from '@/types'
import { invoke } from '@tauri-apps/api/core'

export const useAppStore = defineStore('app', () => {
  // 状态
  const isInitialized = ref(false)
  const hasMasterPassword = ref(false)
  const passwordSkipped = ref(false) // 记录是否跳过了密码设置
  const sidebarCollapsed = ref(false)
  const currentSearchQuery = ref('')
  const typeOrder = ref<RecordType[]>([]) // 记录类型排序

  // 更新相关状态
  const updateModalVisible = ref(false)
  const updateInfo = ref<UpdateCheckResult | null>(null)

  // 设置
  const settings = ref<AppSettings>({
    autoLock: false,
    autoLockTime: 5, // 默认5分钟
    clipboardClearTime: 0, // 默认关闭自动清理
    showPasswordByDefault: false,
    defaultPasswordLength: 16,
    passwordChars: {
      uppercase: true,
      lowercase: true,
      numbers: true,
      symbols: true,
    },
  })

  // 检查是否已设置主密码
  const checkMasterPassword = async (): Promise<boolean> => {
    try {
      const result = await invoke<boolean>('check_master_password')
      hasMasterPassword.value = result
      return result
    } catch {
      return false
    }
  }

  // 设置主密码
  const setMasterPassword = async (password: string): Promise<boolean> => {
    try {
      await invoke('set_master_password', { password })
      hasMasterPassword.value = true
      passwordSkipped.value = false
      return true
    } catch {
      return false
    }
  }

  // 验证主密码
  const verifyMasterPassword = async (password: string): Promise<boolean> => {
    try {
      const result = await invoke<boolean>('verify_master_password', { password })
      return result
    } catch {
      return false
    }
  }

  // 更改主密码
  const changeMasterPassword = async (oldPassword: string, newPassword: string): Promise<boolean> => {
    try {
      await invoke('change_master_password', { oldPassword, newPassword })
      return true
    } catch {
      return false
    }
  }

  // 跳过密码设置，直接使用
  const skipPasswordSetup = () => {
    // 标记为已初始化，但没有设置密码
    isInitialized.value = true
    hasMasterPassword.value = false
    passwordSkipped.value = true // 记录用户选择了跳过
  }

  // 检查是否需要显示密码设置界面
  const shouldShowPasswordSetup = async (): Promise<boolean> => {
    const hasPassword = await checkMasterPassword()
    // 如果已有密码，或者用户选择了跳过，则不显示设置界面
    if (hasPassword || passwordSkipped.value) {
      return false
    }
    return true
  }

  // 更新设置
  const updateSettings = async (newSettings: Partial<AppSettings>) => {
    settings.value = { ...settings.value, ...newSettings }
    try {
      await invoke('save_settings', { settings: settings.value })
    } catch (error) {
      console.error('Failed to save settings:', error)
    }
  }

  // 加载设置
  const loadSettings = async () => {
    try {
      const savedSettings = await invoke<AppSettings>('load_settings')
      if (savedSettings) {
        settings.value = savedSettings
      }
    } catch (error) {
      console.error('Failed to load settings:', error)
    }
  }

  // 切换侧边栏
  const toggleSidebar = () => {
    sidebarCollapsed.value = !sidebarCollapsed.value
  }

  // 显示更新弹窗
  const showUpdateModal = (info: UpdateCheckResult) => {
    updateInfo.value = info
    updateModalVisible.value = true
  }

  // 隐藏更新弹窗
  const hideUpdateModal = () => {
    updateModalVisible.value = false
  }

  // 设置类型排序
  const setTypeOrder = (order: RecordType[]) => {
    typeOrder.value = order
  }

  return {
    isInitialized,
    hasMasterPassword,
    passwordSkipped,
    sidebarCollapsed,
    currentSearchQuery,
    typeOrder,
    settings,
    updateModalVisible,
    updateInfo,
    checkMasterPassword,
    setMasterPassword,
    verifyMasterPassword,
    changeMasterPassword,
    skipPasswordSetup,
    shouldShowPasswordSetup,
    updateSettings,
    loadSettings,
    toggleSidebar,
    showUpdateModal,
    hideUpdateModal,
    setTypeOrder,
  }
}, {
  persist: {
    key: 'codeark-app',
    paths: ['sidebarCollapsed', 'settings', 'passwordSkipped', 'typeOrder'],
  },
})
