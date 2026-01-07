<template>
  <div class="settings-page">
    <div class="settings-header">
      <h1 class="page-title">设置</h1>
    </div>

    <div class="settings-content">
      <!-- 安全设置 -->
      <div class="settings-section">
        <h2 class="section-title">安全设置</h2>

        <div class="setting-item">
          <div class="setting-info">
            <div class="setting-label">自动锁定</div>
            <div class="setting-desc">闲置一段时间后自动锁定程序</div>
          </div>
          <el-switch v-model="settings.autoLock" @change="handleSettingChange" />
        </div>

        <div v-if="settings.autoLock" class="setting-item">
          <div class="setting-info">
            <div class="setting-label">锁定时间</div>
            <div class="setting-desc">闲置多长时间后锁定（分钟）</div>
          </div>
          <el-input-number
            v-model="settings.autoLockTime"
            :min="1"
            :max="60"
            size="small"
            @change="handleSettingChange"
          />
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <div class="setting-label">剪贴板自动清理</div>
            <div class="setting-desc">复制敏感信息后自动清理剪贴板（秒，0为不清理）</div>
          </div>
          <el-input-number
            v-model="settings.clipboardClearTime"
            :min="0"
            :max="300"
            :step="10"
            size="small"
            @change="handleSettingChange"
          />
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <div class="setting-label">{{ appStore.hasMasterPassword ? '修改主密码' : '设置主密码' }}</div>
            <div class="setting-desc">{{ appStore.hasMasterPassword ? '更改程序解锁密码' : '设置主密码可以保护您的敏感数据' }}</div>
          </div>
          <el-button size="small" @click="openPasswordDialog">
            {{ appStore.hasMasterPassword ? '修改密码' : '设置密码' }}
          </el-button>
        </div>
      </div>

      <!-- 密码生成器设置 -->
      <div class="settings-section">
        <h2 class="section-title">密码生成器</h2>

        <div class="setting-item">
          <div class="setting-info">
            <div class="setting-label">默认长度</div>
            <div class="setting-desc">生成密码的默认长度</div>
          </div>
          <el-input-number
            v-model="settings.defaultPasswordLength"
            :min="6"
            :max="64"
            size="small"
            @change="handleSettingChange"
          />
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <div class="setting-label">包含大写字母</div>
            <div class="setting-desc">A-Z</div>
          </div>
          <el-switch v-model="settings.passwordChars.uppercase" @change="handleSettingChange" />
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <div class="setting-label">包含小写字母</div>
            <div class="setting-desc">a-z</div>
          </div>
          <el-switch v-model="settings.passwordChars.lowercase" @change="handleSettingChange" />
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <div class="setting-label">包含数字</div>
            <div class="setting-desc">0-9</div>
          </div>
          <el-switch v-model="settings.passwordChars.numbers" @change="handleSettingChange" />
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <div class="setting-label">包含特殊字符</div>
            <div class="setting-desc">!@#$%^&*()_+-=</div>
          </div>
          <el-switch v-model="settings.passwordChars.symbols" @change="handleSettingChange" />
        </div>

        <!-- 密码生成器预览 -->
        <div class="password-generator">
          <div class="generator-header">
            <span>密码生成器</span>
            <el-button size="small" @click="generatePassword">重新生成</el-button>
          </div>
          <div class="generator-content">
            <code class="generated-password selectable">{{ generatedPassword }}</code>
            <el-button size="small" text @click="copyPassword">
              <el-icon><CopyDocument /></el-icon>
            </el-button>
          </div>
        </div>
      </div>

      <!-- 数据管理 -->
      <div class="settings-section">
        <h2 class="section-title">数据管理</h2>

        <div class="setting-item">
          <div class="setting-info">
            <div class="setting-label">导出数据</div>
            <div class="setting-desc">导出所有数据为加密备份文件</div>
          </div>
          <el-button size="small" @click="handleExport">导出</el-button>
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <div class="setting-label">导入数据</div>
            <div class="setting-desc">从备份文件恢复数据</div>
          </div>
          <el-button size="small" @click="handleImport">导入</el-button>
        </div>
      </div>

      <!-- 关于 -->
      <div class="settings-section">
        <h2 class="section-title">关于</h2>

        <div class="about-info">
          <div class="app-logo">
            <svg viewBox="0 0 32 32" width="48" height="48">
              <path fill="url(#gradient2)" d="M16 2L4 8v16l12 6 12-6V8L16 2zm0 2.5l9 4.5v11l-9 4.5-9-4.5V9l9-4.5zM8 10.5v7l6 3v-7l-6-3zm16 0l-6 3v7l6-3v-7zM16 13l-4.5-2.25v4.5L16 17.5l4.5-2.25v-4.5L16 13z"/>
              <defs>
                <linearGradient id="gradient2" x1="0%" y1="0%" x2="100%" y2="100%">
                  <stop offset="0%" style="stop-color:#409EFF"/>
                  <stop offset="100%" style="stop-color:#67C23A"/>
                </linearGradient>
              </defs>
            </svg>
          </div>
          <div class="app-name">方舟笔记</div>
          <div class="app-version">版本 {{ appVersion }}</div>
          <div class="app-desc">开发者配置管理系统</div>
          <div class="app-links">
            <a class="github-link" href="https://github.com/yanstu/CodeArk" target="_blank" @click.prevent="openGitHub">
              <svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor">
                <path d="M12 0c-6.626 0-12 5.373-12 12 0 5.302 3.438 9.8 8.207 11.387.599.111.793-.261.793-.577v-2.234c-3.338.726-4.033-1.416-4.033-1.416-.546-1.387-1.333-1.756-1.333-1.756-1.089-.745.083-.729.083-.729 1.205.084 1.839 1.237 1.839 1.237 1.07 1.834 2.807 1.304 3.492.997.107-.775.418-1.305.762-1.604-2.665-.305-5.467-1.334-5.467-5.931 0-1.311.469-2.381 1.236-3.221-.124-.303-.535-1.524.117-3.176 0 0 1.008-.322 3.301 1.23.957-.266 1.983-.399 3.003-.404 1.02.005 2.047.138 3.006.404 2.291-1.552 3.297-1.23 3.297-1.23.653 1.653.242 2.874.118 3.176.77.84 1.235 1.911 1.235 3.221 0 4.609-2.807 5.624-5.479 5.921.43.372.823 1.102.823 2.222v3.293c0 .319.192.694.801.576 4.765-1.589 8.199-6.086 8.199-11.386 0-6.627-5.373-12-12-12z"/>
              </svg>
              <span>GitHub</span>
            </a>
          </div>
          <div class="app-copyright">安全存储于本地 · 数据加密保护</div>
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <div class="setting-label">检查更新</div>
            <div class="setting-desc">检查是否有新版本可用</div>
          </div>
          <el-button size="small" :loading="checkingUpdate" @click="handleCheckUpdate">
            {{ checkingUpdate ? '检查中...' : '检查更新' }}
          </el-button>
        </div>
      </div>
    </div>

    <!-- 密码对话框 -->
    <el-dialog v-model="showPasswordDialog" :title="appStore.hasMasterPassword ? '修改主密码' : '设置主密码'" width="400px" destroy-on-close>
      <el-form ref="passwordFormRef" :model="passwordForm" :rules="passwordRules" label-width="100px">
        <el-form-item v-if="appStore.hasMasterPassword" label="当前密码" prop="oldPassword">
          <el-input v-model="passwordForm.oldPassword" type="password" show-password />
        </el-form-item>
        <el-form-item label="新密码" prop="newPassword">
          <el-input v-model="passwordForm.newPassword" type="password" show-password />
        </el-form-item>
        <el-form-item label="确认密码" prop="confirmPassword">
          <el-input v-model="passwordForm.confirmPassword" type="password" show-password />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showPasswordDialog = false">取消</el-button>
        <el-button type="primary" :loading="changingPassword" @click="handlePasswordSubmit">确定</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue'
import { CopyDocument } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox, type FormInstance, type FormRules } from 'element-plus'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import { save, open } from '@tauri-apps/plugin-dialog'
import { writeTextFile, readTextFile } from '@tauri-apps/plugin-fs'
import { invoke } from '@tauri-apps/api/core'
import { open as shellOpen } from '@tauri-apps/plugin-shell'
import { getVersion } from '@tauri-apps/api/app'
import { useAppStore } from '@/stores/app'
import { useRecordStore } from '@/stores/records'
import { UpdateService } from '@/services/update'

const appStore = useAppStore()
const recordStore = useRecordStore()

// 应用版本
const appVersion = ref('1.0.0')

// 设置
const settings = reactive({ ...appStore.settings })

// 密码生成器
const generatedPassword = ref('')

// 检查更新
const checkingUpdate = ref(false)

// 修改密码
const showPasswordDialog = ref(false)
const changingPassword = ref(false)
const passwordFormRef = ref<FormInstance>()
const passwordForm = reactive({
  oldPassword: '',
  newPassword: '',
  confirmPassword: '',
})

const validateConfirmPassword = (_rule: any, value: string, callback: any) => {
  if (value !== passwordForm.newPassword) {
    callback(new Error('两次输入的密码不一致'))
  } else {
    callback()
  }
}

const passwordRules: FormRules = {
  oldPassword: [{ required: true, message: '请输入当前密码', trigger: 'blur' }],
  newPassword: [
    { required: true, message: '请输入新密码', trigger: 'blur' },
    { min: 6, message: '密码长度不能少于6位', trigger: 'blur' },
  ],
  confirmPassword: [
    { required: true, message: '请确认新密码', trigger: 'blur' },
    { validator: validateConfirmPassword, trigger: 'blur' },
  ],
}

// 打开密码对话框
const openPasswordDialog = () => {
  passwordForm.oldPassword = ''
  passwordForm.newPassword = ''
  passwordForm.confirmPassword = ''
  showPasswordDialog.value = true
}

// 保存设置
const handleSettingChange = () => {
  appStore.updateSettings(settings)
}

// 生成密码
const generatePassword = () => {
  let chars = ''
  if (settings.passwordChars.uppercase) chars += 'ABCDEFGHIJKLMNOPQRSTUVWXYZ'
  if (settings.passwordChars.lowercase) chars += 'abcdefghijklmnopqrstuvwxyz'
  if (settings.passwordChars.numbers) chars += '0123456789'
  if (settings.passwordChars.symbols) chars += '!@#$%^&*()_+-=[]{}|;:,.<>?'

  if (!chars) chars = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'

  let password = ''
  for (let i = 0; i < settings.defaultPasswordLength; i++) {
    password += chars.charAt(Math.floor(Math.random() * chars.length))
  }
  generatedPassword.value = password
}

// 复制密码
const copyPassword = async () => {
  await writeText(generatedPassword.value)
  ElMessage.success('已复制到剪贴板')
}

// 提交密码（设置或修改）
const handlePasswordSubmit = async () => {
  // 根据是否有主密码，动态验证表单
  const fieldsToValidate = appStore.hasMasterPassword
    ? ['oldPassword', 'newPassword', 'confirmPassword']
    : ['newPassword', 'confirmPassword']

  const valid = await passwordFormRef.value?.validateField(fieldsToValidate).catch(() => false)
  if (!valid) return

  changingPassword.value = true
  try {
    let success: boolean
    if (appStore.hasMasterPassword) {
      // 修改密码
      success = await appStore.changeMasterPassword(passwordForm.oldPassword, passwordForm.newPassword)
      if (success) {
        ElMessage.success('密码修改成功')
      } else {
        ElMessage.error('当前密码错误')
      }
    } else {
      // 首次设置密码
      success = await appStore.setMasterPassword(passwordForm.newPassword)
      if (success) {
        ElMessage.success('主密码设置成功')
      } else {
        ElMessage.error('设置失败，请重试')
      }
    }

    if (success) {
      showPasswordDialog.value = false
      passwordForm.oldPassword = ''
      passwordForm.newPassword = ''
      passwordForm.confirmPassword = ''
    }
  } finally {
    changingPassword.value = false
  }
}

// 导出数据
const handleExport = async () => {
  try {
    // 选择保存路径
    const filePath = await save({
      defaultPath: `方舟笔记-备份-${new Date().toISOString().slice(0, 10)}.json`,
      filters: [{
        name: '方舟笔记备份',
        extensions: ['json']
      }]
    })

    if (!filePath) return

    // 获取导出数据
    const exportData = await invoke('export_data')

    // 写入文件
    await writeTextFile(filePath, JSON.stringify(exportData, null, 2))
    ElMessage.success('数据导出成功')
  } catch (error) {
    console.error('Export failed:', error)
    ElMessage.error('导出失败: ' + (error as Error).message)
  }
}

// 导入数据
const handleImport = async () => {
  try {
    // 选择文件
    const filePath = await open({
      filters: [{
        name: '方舟笔记备份',
        extensions: ['json']
      }],
      multiple: false
    })

    if (!filePath) return

    // 确认导入
    await ElMessageBox.confirm(
      '导入将覆盖现有数据，是否继续？',
      '确认导入',
      {
        confirmButtonText: '确认',
        cancelButtonText: '取消',
        type: 'warning'
      }
    )

    // 读取文件
    const content = await readTextFile(filePath as string)
    const importData = JSON.parse(content)

    // 导入数据
    await invoke('import_data', { data: importData })

    // 重新加载数据
    await recordStore.loadAll()

    ElMessage.success('数据导入成功')
  } catch (error) {
    if ((error as string) === 'cancel') return
    console.error('Import failed:', error)
    ElMessage.error('导入失败: ' + (error as Error).message)
  }
}

onMounted(async () => {
  generatePassword()
  // 获取应用版本
  try {
    appVersion.value = await getVersion()
  } catch (error) {
    console.error('获取版本失败:', error)
  }
})

// 打开 GitHub
const openGitHub = async () => {
  try {
    await shellOpen('https://github.com/yanstu/CodeArk')
  } catch (error) {
    console.error('打开链接失败:', error)
  }
}

// 检查更新
const handleCheckUpdate = async () => {
  checkingUpdate.value = true
  try {
    const result = await UpdateService.checkForUpdate()
    if (result.has_update) {
      // 通过事件触发更新弹窗
      appStore.showUpdateModal(result)
    } else {
      ElMessage.success('当前已是最新版本')
    }
  } catch (error) {
    console.error('检查更新失败:', error)
    ElMessage.error('检查更新失败，请稍后重试')
  } finally {
    checkingUpdate.value = false
  }
}
</script>

<style lang="scss" scoped>
.settings-page {
  height: 100%;
  overflow-y: auto;
  padding: 20px 24px;
}

.settings-header {
  margin-bottom: 24px;
}

.page-title {
  font-size: 20px;
  font-weight: 600;
  color: var(--text-color-primary);
  margin: 0;
}

.settings-content {
  max-width: 600px;
}

.settings-section {
  background-color: var(--bg-color-overlay);
  border-radius: var(--border-radius-large);
  padding: 20px;
  margin-bottom: 20px;
}

.section-title {
  font-size: 16px;
  font-weight: 500;
  color: var(--text-color-primary);
  margin: 0 0 16px 0;
  padding-bottom: 12px;
  border-bottom: 1px solid var(--border-color-lighter);
}

.setting-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 0;

  &:not(:last-child) {
    border-bottom: 1px solid var(--border-color-lighter);
  }
}

.setting-info {
  flex: 1;
}

.setting-label {
  font-size: 14px;
  color: var(--text-color-primary);
  margin-bottom: 4px;
}

.setting-desc {
  font-size: 12px;
  color: var(--text-color-secondary);
}

.password-generator {
  margin-top: 16px;
  padding: 16px;
  background-color: var(--bg-color);
  border-radius: var(--border-radius-base);
}

.generator-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 12px;
  font-size: 14px;
  color: var(--text-color-secondary);
}

.generator-content {
  display: flex;
  align-items: center;
  gap: 8px;
}

.generated-password {
  flex: 1;
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 16px;
  padding: 12px;
  background-color: var(--bg-color-overlay);
  border-radius: var(--border-radius-small);
  word-break: break-all;
}

.about-info {
  text-align: center;
  padding: 20px 0;
}

.app-logo {
  margin-bottom: 12px;

  svg {
    filter: drop-shadow(0 4px 12px rgba(64, 158, 255, 0.3));
  }
}

.app-name {
  font-size: 24px;
  font-weight: 600;
  background: linear-gradient(135deg, #409EFF, #67C23A);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
  margin-bottom: 8px;
}

.app-version {
  font-size: 14px;
  color: var(--text-color-secondary);
  margin-bottom: 8px;
}

.app-desc {
  font-size: 14px;
  color: var(--text-color-regular);
  margin-bottom: 12px;
}

.app-links {
  margin-bottom: 16px;
}

.github-link {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 16px;
  background-color: var(--bg-color);
  border-radius: 20px;
  color: var(--text-color-regular);
  text-decoration: none;
  font-size: 13px;
  transition: all 0.2s;
  cursor: pointer;

  &:hover {
    background-color: #24292e;
    color: #fff;
  }
}

.app-copyright {
  font-size: 12px;
  color: var(--text-color-placeholder);
}
</style>
