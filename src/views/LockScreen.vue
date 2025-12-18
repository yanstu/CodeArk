<template>
  <div class="lock-screen">
    <div class="lock-container animate-scale-in">
      <!-- Logo -->
      <div class="logo-section">
        <div class="logo">
          <svg viewBox="0 0 32 32" width="64" height="64">
            <path fill="url(#gradient)" d="M16 2L4 8v16l12 6 12-6V8L16 2zm0 2.5l9 4.5v11l-9 4.5-9-4.5V9l9-4.5zM8 10.5v7l6 3v-7l-6-3zm16 0l-6 3v7l6-3v-7zM16 13l-4.5-2.25v4.5L16 17.5l4.5-2.25v-4.5L16 13z"/>
            <defs>
              <linearGradient id="gradient" x1="0%" y1="0%" x2="100%" y2="100%">
                <stop offset="0%" style="stop-color:#409EFF"/>
                <stop offset="100%" style="stop-color:#67C23A"/>
              </linearGradient>
            </defs>
          </svg>
        </div>
        <h1 class="app-name">方舟笔记</h1>
        <p class="app-desc">开发者配置管理系统</p>
      </div>

      <!-- 登录表单 -->
      <div class="form-section">
        <!-- 首次设置密码 -->
        <template v-if="showSetupForm">
          <div class="form-title">设置主密码</div>
          <p class="form-hint">设置主密码可以保护您的敏感数据。您也可以稍后在设置中配置。</p>

          <el-form ref="setupFormRef" :model="setupForm" :rules="setupRules" @submit.prevent="handleSetup">
            <el-form-item prop="password">
              <el-input
                v-model="setupForm.password"
                type="password"
                placeholder="请输入主密码"
                :prefix-icon="Lock"
                show-password
                size="large"
              />
            </el-form-item>
            <el-form-item prop="confirmPassword">
              <el-input
                v-model="setupForm.confirmPassword"
                type="password"
                placeholder="请确认主密码"
                :prefix-icon="Lock"
                show-password
                size="large"
                @keyup.enter="handleSetup"
              />
            </el-form-item>
            <el-form-item>
              <el-button type="primary" size="large" class="submit-btn" :loading="loading" @click="handleSetup">
                设置并开始使用
              </el-button>
            </el-form-item>
            <el-form-item>
              <el-button size="large" class="skip-btn" @click="handleSkip">
                暂不设置，直接使用
              </el-button>
            </el-form-item>
          </el-form>
        </template>

        <!-- 解锁登录 -->
        <template v-else>
          <div class="form-title">欢迎回来</div>
          <p class="form-hint">请输入主密码解锁</p>

          <el-form ref="loginFormRef" :model="loginForm" :rules="loginRules" @submit.prevent="handleLogin">
            <el-form-item prop="password">
              <el-input
                ref="passwordInputRef"
                v-model="loginForm.password"
                type="password"
                placeholder="请输入主密码"
                :prefix-icon="Lock"
                show-password
                size="large"
                @keyup.enter="handleLogin"
              />
            </el-form-item>
            <el-form-item>
              <el-button type="primary" size="large" class="submit-btn" :loading="loading" @click="handleLogin">
                解锁
              </el-button>
            </el-form-item>
          </el-form>

          <div v-if="errorCount > 0" class="error-hint">
            密码错误 {{ errorCount }} 次
          </div>
        </template>
      </div>

      <!-- 版权信息 -->
      <div class="footer">
        <span>安全存储于本地 · 数据加密保护</span>
      </div>
    </div>

    <!-- 背景装饰 -->
    <div class="bg-decoration">
      <div class="circle circle-1"></div>
      <div class="circle circle-2"></div>
      <div class="circle circle-3"></div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted, nextTick, computed } from 'vue'
import { Lock } from '@element-plus/icons-vue'
import { ElMessage, type FormInstance, type FormRules } from 'element-plus'
import { useAppStore } from '@/stores/app'

const props = defineProps<{
  showSetup?: boolean // 是否显示密码设置界面
}>()

const emit = defineEmits<{
  unlock: []
}>()

const appStore = useAppStore()

const hasPassword = ref(false)
const loading = ref(false)
const errorCount = ref(0)
const passwordInputRef = ref<HTMLInputElement>()
const setupFormRef = ref<FormInstance>()
const loginFormRef = ref<FormInstance>()

// 显示设置还是登录界面
const showSetupForm = computed(() => {
  // 如果 prop 明确指定，则优先使用
  if (props.showSetup !== undefined) {
    return props.showSetup
  }
  // 否则根据是否有密码决定
  return !hasPassword.value
})

// 设置密码表单
const setupForm = reactive({
  password: '',
  confirmPassword: '',
})

const validateConfirmPassword = (_rule: any, value: string, callback: any) => {
  if (value !== setupForm.password) {
    callback(new Error('两次输入的密码不一致'))
  } else {
    callback()
  }
}

const setupRules: FormRules = {
  password: [
    { required: true, message: '请输入主密码', trigger: 'blur' },
    { min: 6, message: '密码长度不能少于6位', trigger: 'blur' },
  ],
  confirmPassword: [
    { required: true, message: '请确认主密码', trigger: 'blur' },
    { validator: validateConfirmPassword, trigger: 'blur' },
  ],
}

// 登录表单
const loginForm = reactive({
  password: '',
})

const loginRules: FormRules = {
  password: [
    { required: true, message: '请输入主密码', trigger: 'blur' },
  ],
}

// 检查是否已设置密码
onMounted(async () => {
  hasPassword.value = await appStore.checkMasterPassword()
  await nextTick()
  passwordInputRef.value?.focus()
})

// 设置主密码
const handleSetup = async () => {
  const valid = await setupFormRef.value?.validate().catch(() => false)
  if (!valid) return

  loading.value = true
  try {
    const success = await appStore.setMasterPassword(setupForm.password)
    if (success) {
      ElMessage.success('主密码设置成功')
      emit('unlock')
    } else {
      ElMessage.error('设置失败，请重试')
    }
  } finally {
    loading.value = false
  }
}

// 跳过密码设置，直接使用
const handleSkip = () => {
  appStore.skipPasswordSetup()
  emit('unlock')
}

// 登录解锁
const handleLogin = async () => {
  const valid = await loginFormRef.value?.validate().catch(() => false)
  if (!valid) return

  loading.value = true
  try {
    const success = await appStore.verifyMasterPassword(loginForm.password)
    if (success) {
      emit('unlock')
      errorCount.value = 0
    } else {
      errorCount.value++
      ElMessage.error('密码错误')
      loginForm.password = ''
    }
  } finally {
    loading.value = false
  }
}
</script>

<style lang="scss" scoped>
.lock-screen {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(135deg, #f5f7fa 0%, #e4e8eb 100%);
  overflow: hidden;
}

.lock-container {
  position: relative;
  z-index: 10;
  width: 400px;
  padding: 48px 40px;
  background: #fff;
  border-radius: 20px;
  box-shadow: 0 20px 60px rgba(0, 0, 0, 0.1);
}

.logo-section {
  text-align: center;
  margin-bottom: 32px;

  .logo {
    display: inline-flex;
    margin-bottom: 16px;

    svg {
      filter: drop-shadow(0 4px 12px rgba(64, 158, 255, 0.3));
    }
  }

  .app-name {
    font-size: 28px;
    font-weight: 600;
    background: linear-gradient(135deg, #409EFF, #67C23A);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
    margin-bottom: 8px;
  }

  .app-desc {
    color: var(--text-color-secondary);
    font-size: 14px;
  }
}

.form-section {
  .form-title {
    font-size: 18px;
    font-weight: 500;
    color: var(--text-color-primary);
    margin-bottom: 8px;
    text-align: center;
  }

  .form-hint {
    font-size: 13px;
    color: var(--text-color-secondary);
    margin-bottom: 24px;
    text-align: center;
    line-height: 1.6;
  }
}

.submit-btn {
  width: 100%;
  height: 44px;
  font-size: 15px;
  border-radius: 22px;
  transition: all 0.3s;

  &:hover {
    transform: translateY(-2px);
    box-shadow: 0 6px 20px rgba(64, 158, 255, 0.4);
  }
}

.skip-btn {
  width: 100%;
  height: 40px;
  font-size: 14px;
  border-radius: 20px;
  color: var(--text-color-secondary);
  border-color: var(--border-color);

  &:hover {
    color: var(--primary-color);
    border-color: var(--primary-color);
  }
}

.error-hint {
  text-align: center;
  color: var(--danger-color);
  font-size: 13px;
  margin-top: 16px;
}

.footer {
  text-align: center;
  margin-top: 32px;
  color: var(--text-color-placeholder);
  font-size: 12px;
}

// 背景装饰
.bg-decoration {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  pointer-events: none;
  overflow: hidden;

  .circle {
    position: absolute;
    border-radius: 50%;
    opacity: 0.5;
  }

  .circle-1 {
    width: 400px;
    height: 400px;
    background: linear-gradient(135deg, rgba(64, 158, 255, 0.1), transparent);
    top: -150px;
    right: -100px;
  }

  .circle-2 {
    width: 300px;
    height: 300px;
    background: linear-gradient(135deg, rgba(103, 194, 58, 0.1), transparent);
    bottom: -100px;
    left: -50px;
  }

  .circle-3 {
    width: 200px;
    height: 200px;
    background: linear-gradient(135deg, rgba(230, 162, 60, 0.1), transparent);
    top: 50%;
    left: 10%;
  }
}

// Element Plus 样式覆盖
:deep(.el-input__wrapper) {
  border-radius: 12px;
  padding: 4px 16px;
}

:deep(.el-form-item) {
  margin-bottom: 20px;

  &:last-child {
    margin-bottom: 0;
  }
}
</style>
