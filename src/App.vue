<template>
  <div class="app-container" :class="{ 'is-locked': isLocked }">
    <!-- 自定义标题栏 -->
    <TitleBar v-if="!isLocked" ref="titleBarRef" />

    <!-- 锁定页面 -->
    <LockScreen v-if="isLocked" :show-setup="showPasswordSetup" @unlock="handleUnlock" />

    <!-- 主内容 -->
    <div v-else class="app-main">
      <router-view v-slot="{ Component }">
        <transition name="fade" mode="out-in">
          <component :is="Component" />
        </transition>
      </router-view>
    </div>

    <!-- 更新弹窗 -->
    <UpdateModal
      v-model="appStore.updateModalVisible"
      :update-info="appStore.updateInfo"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import { useAppStore } from '@/stores/app'
import TitleBar from '@/components/TitleBar.vue'
import LockScreen from '@/views/LockScreen.vue'
import UpdateModal from '@/components/UpdateModal.vue'
import { UpdateService } from '@/services/update'

const appStore = useAppStore()
const isLocked = ref(true)
const showPasswordSetup = ref(false) // 是否显示密码设置界面
const titleBarRef = ref<InstanceType<typeof TitleBar>>()
let idleTimer: number | null = null

// 禁用浏览器右键菜单
const handleContextMenu = (e: MouseEvent) => {
  e.preventDefault()
}

// 检查是否已设置主密码
onMounted(async () => {
  // 检查是否需要显示密码设置界面
  const needSetup = await appStore.shouldShowPasswordSetup()
  showPasswordSetup.value = needSetup

  if (needSetup) {
    // 需要设置密码或首次使用
    isLocked.value = true
  } else {
    // 已跳过或已有密码
    const hasPassword = appStore.hasMasterPassword
    if (hasPassword) {
      // 有密码，需要解锁
      isLocked.value = true
    } else {
      // 跳过了密码设置，直接进入
      isLocked.value = false
    }
  }

  // 启动空闲检测
  startIdleDetection()

  // 添加全局键盘事件监听
  document.addEventListener('keydown', handleGlobalKeydown)

  // 禁用浏览器右键菜单
  document.addEventListener('contextmenu', handleContextMenu)

  // 初始化更新监听器
  try {
    UpdateService.setUpdateCallback((result) => {
      appStore.showUpdateModal(result)
    })
    await UpdateService.initUpdateListener()
  } catch (error) {
    console.error('初始化更新监听器失败:', error)
  }
})

// 处理解锁
const handleUnlock = () => {
  isLocked.value = false
  resetIdleTimer()
}

// 全局键盘事件处理
const handleGlobalKeydown = (e: KeyboardEvent) => {
  // 阻止浏览器默认快捷键
  if (e.ctrlKey || e.metaKey) {
    switch (e.key.toLowerCase()) {
      case 'f':
        // Ctrl+F 聚焦搜索框
        e.preventDefault()
        if (!isLocked.value && titleBarRef.value) {
          titleBarRef.value.focusSearch()
        }
        break
      case 'p': // 打印
      case 'g': // 查找下一个
      case 's': // 保存
      case 'u': // 查看源代码
      case 'j': // 下载
      case 'h': // 历史记录
      case 'd': // 书签
        e.preventDefault()
        break
    }
  }

  // Ctrl+Shift 组合键
  if ((e.ctrlKey || e.metaKey) && e.shiftKey) {
    switch (e.key.toLowerCase()) {
      case 'i': // 开发者工具
      case 'j': // 控制台
      case 'c': // 元素检查
        if (import.meta.env.PROD) {
          e.preventDefault()
        }
        break
    }
  }

  // 阻止F5刷新
  if (e.key === 'F5') {
    e.preventDefault()
  }

  // 阻止F7 光标浏览
  if (e.key === 'F7') {
    e.preventDefault()
  }

  // 阻止F12开发者工具（生产环境）
  if (e.key === 'F12' && import.meta.env.PROD) {
    e.preventDefault()
  }
}

// 空闲检测
const startIdleDetection = () => {
  if (appStore.settings.autoLock) {
    resetIdleTimer()
    document.addEventListener('mousemove', resetIdleTimer)
    document.addEventListener('keydown', resetIdleTimer)
    document.addEventListener('click', resetIdleTimer)
  }
}

const resetIdleTimer = () => {
  if (idleTimer) {
    clearTimeout(idleTimer)
  }
  if (appStore.settings.autoLock && !isLocked.value) {
    idleTimer = window.setTimeout(() => {
      isLocked.value = true
    }, appStore.settings.autoLockTime * 60 * 1000) // 分钟转毫秒
  }
}

onUnmounted(() => {
  if (idleTimer) {
    clearTimeout(idleTimer)
  }
  document.removeEventListener('mousemove', resetIdleTimer)
  document.removeEventListener('keydown', resetIdleTimer)
  document.removeEventListener('click', resetIdleTimer)
  document.removeEventListener('keydown', handleGlobalKeydown)
  document.removeEventListener('contextmenu', handleContextMenu)

  // 清理更新监听器
  UpdateService.destroyUpdateListener()
})
</script>

<style lang="scss">
.app-container {
  width: 100vw;
  height: 100vh;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  background-color: var(--bg-color);

  &.is-locked {
    .app-main {
      display: none;
    }
  }
}

.app-main {
  flex: 1;
  overflow: hidden;
  display: flex;
}

// 页面切换动画
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
