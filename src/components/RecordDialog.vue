<template>
  <el-dialog
    :model-value="modelValue"
    :title="record ? '编辑记录' : '新建记录'"
    width="700px"
    destroy-on-close
    @update:model-value="$emit('update:modelValue', $event)"
    @close="handleClose"
  >
    <el-form ref="formRef" :model="form" :rules="rules" label-width="100px" class="record-form">
      <!-- 基本信息 -->
      <el-form-item label="记录类型" prop="type">
        <el-select v-model="form.type" placeholder="请选择记录类型" :disabled="!!record" style="width: 100%">
          <el-option
            v-for="config in typeConfigs"
            :key="config.type"
            :label="config.name"
            :value="config.type"
          >
            <div class="type-option">
              <el-icon :style="{ color: config.color }">
                <component :is="config.icon" />
              </el-icon>
              <span>{{ config.name }}</span>
            </div>
          </el-option>
        </el-select>
      </el-form-item>

      <el-form-item label="名称" prop="name">
        <el-input v-model="form.name" placeholder="请输入记录名称" />
      </el-form-item>

      <!-- 根据类型显示不同字段 -->
      <template v-if="form.type === RecordType.Server">
        <el-form-item label="协议" prop="data.protocol">
          <el-select v-model="form.data.protocol" style="width: 100%">
            <el-option label="SSH" value="ssh" />
            <el-option label="RDP" value="rdp" />
            <el-option label="VNC" value="vnc" />
            <el-option label="Telnet" value="telnet" />
            <el-option label="其他" value="other" />
          </el-select>
        </el-form-item>
        <el-form-item label="主机地址" prop="data.host">
          <el-input v-model="form.data.host" placeholder="IP地址或域名" />
        </el-form-item>
        <el-form-item label="端口" prop="data.port">
          <el-input-number v-model="form.data.port" :min="1" :max="65535" style="width: 100%" />
        </el-form-item>
        <el-form-item label="用户名" prop="data.username">
          <el-input v-model="form.data.username" />
        </el-form-item>
        <el-form-item label="密码" prop="data.password">
          <el-input v-model="form.data.password" type="password" show-password>
            <template #append>
              <el-button @click="generatePassword">生成</el-button>
            </template>
          </el-input>
        </el-form-item>
        <el-form-item label="私钥">
          <el-input v-model="form.data.privateKey" type="textarea" :rows="3" placeholder="SSH私钥（可选）" />
        </el-form-item>
      </template>

      <template v-else-if="form.type === RecordType.Database">
        <el-form-item label="数据库类型" prop="data.dbType">
          <el-select v-model="form.data.dbType" style="width: 100%">
            <el-option label="MySQL" value="mysql" />
            <el-option label="PostgreSQL" value="postgresql" />
            <el-option label="MongoDB" value="mongodb" />
            <el-option label="Redis" value="redis" />
            <el-option label="SQL Server" value="sqlserver" />
            <el-option label="Oracle" value="oracle" />
            <el-option label="SQLite" value="sqlite" />
            <el-option label="其他" value="other" />
          </el-select>
        </el-form-item>
        <el-form-item label="主机地址" prop="data.host">
          <el-input v-model="form.data.host" />
        </el-form-item>
        <el-form-item label="端口" prop="data.port">
          <el-input-number v-model="form.data.port" :min="1" :max="65535" style="width: 100%" />
        </el-form-item>
        <el-form-item label="数据库名" prop="data.database">
          <el-input v-model="form.data.database" />
        </el-form-item>
        <el-form-item label="用户名" prop="data.username">
          <el-input v-model="form.data.username" />
        </el-form-item>
        <el-form-item label="密码" prop="data.password">
          <el-input v-model="form.data.password" type="password" show-password />
        </el-form-item>
        <el-form-item label="连接字符串">
          <el-input v-model="form.data.connectionString" placeholder="完整连接字符串（可选）" />
        </el-form-item>
      </template>

      <template v-else-if="form.type === RecordType.ApiKey">
        <el-form-item label="服务商" prop="data.provider">
          <el-input v-model="form.data.provider" placeholder="如: OpenAI, AWS, Aliyun" />
        </el-form-item>
        <el-form-item label="API Key" prop="data.apiKey">
          <el-input v-model="form.data.apiKey" type="password" show-password />
        </el-form-item>
        <el-form-item label="Secret Key">
          <el-input v-model="form.data.secretKey" type="password" show-password />
        </el-form-item>
        <el-form-item label="Access Token">
          <el-input v-model="form.data.accessToken" type="password" show-password />
        </el-form-item>
        <el-form-item label="过期时间">
          <el-date-picker v-model="form.data.expiresAt" type="datetime" style="width: 100%" />
        </el-form-item>
        <el-form-item label="文档链接">
          <el-input v-model="form.data.docUrl" placeholder="API文档URL" />
        </el-form-item>
      </template>

      <template v-else-if="form.type === RecordType.WebUrl">
        <el-form-item label="URL" prop="data.url">
          <el-input v-model="form.data.url" placeholder="https://" />
        </el-form-item>
        <el-form-item label="用户名">
          <el-input v-model="form.data.username" />
        </el-form-item>
        <el-form-item label="密码">
          <el-input v-model="form.data.password" type="password" show-password />
        </el-form-item>
        <el-form-item label="描述">
          <el-input v-model="form.data.description" type="textarea" :rows="2" />
        </el-form-item>
      </template>

      <template v-else-if="form.type === RecordType.CodeSnippet">
        <el-form-item label="编程语言" prop="data.language">
          <el-select v-model="form.data.language" filterable allow-create style="width: 100%">
            <el-option label="JavaScript" value="javascript" />
            <el-option label="TypeScript" value="typescript" />
            <el-option label="Python" value="python" />
            <el-option label="Java" value="java" />
            <el-option label="Go" value="go" />
            <el-option label="Rust" value="rust" />
            <el-option label="C#" value="csharp" />
            <el-option label="PHP" value="php" />
            <el-option label="SQL" value="sql" />
            <el-option label="Shell" value="shell" />
            <el-option label="HTML" value="html" />
            <el-option label="CSS" value="css" />
            <el-option label="JSON" value="json" />
            <el-option label="XML" value="xml" />
            <el-option label="Markdown" value="markdown" />
          </el-select>
        </el-form-item>
        <el-form-item label="代码" prop="data.code">
          <div class="code-editor-wrapper">
            <CodeEditor v-model="form.data.code" :language="form.data.language" />
          </div>
        </el-form-item>
        <el-form-item label="描述">
          <el-input v-model="form.data.description" type="textarea" :rows="2" />
        </el-form-item>
      </template>

      <template v-else-if="form.type === RecordType.Command">
        <el-form-item label="命令" prop="data.command">
          <el-input v-model="form.data.command" type="textarea" :rows="3" placeholder="输入命令内容" />
        </el-form-item>
        <el-form-item label="参数说明">
          <el-input v-model="form.data.params" type="textarea" :rows="2" />
        </el-form-item>
        <el-form-item label="平台">
          <el-select v-model="form.data.platform" style="width: 100%">
            <el-option label="所有平台" value="all" />
            <el-option label="Windows" value="windows" />
            <el-option label="Linux" value="linux" />
            <el-option label="macOS" value="macos" />
          </el-select>
        </el-form-item>
        <el-form-item label="描述">
          <el-input v-model="form.data.description" type="textarea" :rows="2" />
        </el-form-item>
      </template>

      <!-- 通用字段 -->
      <el-divider content-position="left">组织信息</el-divider>

      <el-form-item label="文件夹">
        <el-tree-select
          v-model="form.folderId"
          :data="folderTreeOptions"
          :props="{ label: 'name', value: 'id', children: 'children' }"
          placeholder="选择文件夹（可选）"
          clearable
          check-strictly
          :render-after-expand="false"
          style="width: 100%"
        />
      </el-form-item>

      <el-form-item label="标签">
        <el-select v-model="form.tagIds" multiple placeholder="选择标签（可选）" style="width: 100%">
          <el-option
            v-for="tag in recordStore.tags"
            :key="tag.id"
            :label="tag.name"
            :value="tag.id"
          >
            <div class="tag-option">
              <span class="tag-dot" :style="{ backgroundColor: tag.color }"></span>
              <span>{{ tag.name }}</span>
            </div>
          </el-option>
        </el-select>
      </el-form-item>

      <el-form-item label="备注">
        <el-input v-model="form.notes" type="textarea" :rows="3" placeholder="添加备注信息" />
      </el-form-item>
    </el-form>

    <template #footer>
      <el-button @click="$emit('update:modelValue', false)">取消</el-button>
      <el-button type="primary" :loading="saving" @click="handleSave">保存</el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, reactive, watch, computed } from 'vue'
import type { FormInstance, FormRules } from 'element-plus'
import { ElMessage } from 'element-plus'
import { useRecordStore } from '@/stores/records'
import { useAppStore } from '@/stores/app'
import { RecordType, RECORD_TYPE_CONFIG, type Record } from '@/types'
import CodeEditor from '@/components/CodeEditor.vue'

const props = defineProps<{
  modelValue: boolean
  record?: Record | null
  defaultType?: RecordType
  defaultFolderId?: string
  defaultTagIds?: string[]
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  saved: []
}>()

const recordStore = useRecordStore()
const appStore = useAppStore()

const formRef = ref<FormInstance>()
const saving = ref(false)

const typeConfigs = Object.values(RECORD_TYPE_CONFIG)

// 文件夹树形选项
const folderTreeOptions = computed(() => recordStore.folderTree)

// 表单数据
const getDefaultData = (type: RecordType) => {
  switch (type) {
    case RecordType.Server:
      return { protocol: 'ssh', host: '', port: 22, username: '', password: '', privateKey: '' }
    case RecordType.Database:
      return { dbType: 'mysql', host: '', port: 3306, database: '', username: '', password: '', connectionString: '' }
    case RecordType.ApiKey:
      return { provider: '', apiKey: '', secretKey: '', accessToken: '', expiresAt: undefined, docUrl: '' }
    case RecordType.WebUrl:
      return { url: '', username: '', password: '', description: '' }
    case RecordType.CodeSnippet:
      return { language: 'javascript', code: '', description: '' }
    case RecordType.Command:
      return { command: '', params: '', platform: 'all', description: '' }
    default:
      return {}
  }
}

const form = reactive({
  type: props.defaultType || RecordType.Server,
  name: '',
  folderId: undefined as string | undefined,
  tagIds: [] as string[],
  notes: '',
  data: getDefaultData(props.defaultType || RecordType.Server) as any,
})

// 监听类型变化，重置数据
watch(() => form.type, (newType) => {
  form.data = getDefaultData(newType)
})

// 监听记录变化，填充表单
watch(() => props.record, (newRecord) => {
  if (newRecord) {
    form.type = newRecord.type
    form.name = newRecord.name
    form.folderId = newRecord.folderId
    form.tagIds = [...newRecord.tagIds]
    form.notes = newRecord.notes || ''
    form.data = { ...(newRecord as any).data }
  } else {
    // 新建记录时使用默认值
    form.type = props.defaultType || RecordType.Server
    form.name = ''
    form.folderId = props.defaultFolderId
    form.tagIds = props.defaultTagIds ? [...props.defaultTagIds] : []
    form.notes = ''
    form.data = getDefaultData(form.type)
  }
}, { immediate: true })

// 监听默认值变化（对话框打开时更新）
watch([() => props.modelValue, () => props.defaultType, () => props.defaultFolderId, () => props.defaultTagIds], ([visible]) => {
  if (visible && !props.record) {
    // 新建记录时应用默认值
    if (props.defaultType) {
      form.type = props.defaultType
      form.data = getDefaultData(form.type)
    }
    if (props.defaultFolderId) {
      form.folderId = props.defaultFolderId
    }
    if (props.defaultTagIds && props.defaultTagIds.length > 0) {
      form.tagIds = [...props.defaultTagIds]
    }
  }
})

// 表单验证规则
const rules: FormRules = {
  type: [{ required: true, message: '请选择记录类型', trigger: 'change' }],
  name: [{ required: true, message: '请输入记录名称', trigger: 'blur' }],
  'data.host': [{ required: true, message: '请输入主机地址', trigger: 'blur' }],
  'data.url': [{ required: true, message: '请输入URL', trigger: 'blur' }],
  'data.apiKey': [{ required: true, message: '请输入API Key', trigger: 'blur' }],
  'data.command': [{ required: true, message: '请输入命令内容', trigger: 'blur' }],
  'data.code': [{ required: true, message: '请输入代码内容', trigger: 'blur' }],
  'data.language': [{ required: true, message: '请选择编程语言', trigger: 'change' }],
}

// 生成密码
const generatePassword = () => {
  const { defaultPasswordLength, passwordChars } = appStore.settings
  let chars = ''
  if (passwordChars.uppercase) chars += 'ABCDEFGHIJKLMNOPQRSTUVWXYZ'
  if (passwordChars.lowercase) chars += 'abcdefghijklmnopqrstuvwxyz'
  if (passwordChars.numbers) chars += '0123456789'
  if (passwordChars.symbols) chars += '!@#$%^&*()_+-=[]{}|;:,.<>?'

  if (!chars) chars = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'

  let password = ''
  for (let i = 0; i < defaultPasswordLength; i++) {
    password += chars.charAt(Math.floor(Math.random() * chars.length))
  }
  form.data.password = password
}

// 保存
const handleSave = async () => {
  const valid = await formRef.value?.validate().catch(() => false)
  if (!valid) return

  saving.value = true
  try {
    if (props.record) {
      await recordStore.updateRecord(props.record.id, {
        name: form.name,
        folderId: form.folderId,
        tagIds: form.tagIds,
        notes: form.notes,
        data: form.data,
      } as any)
      ElMessage.success('更新成功')
    } else {
      await recordStore.createRecord({
        type: form.type,
        name: form.name,
        folderId: form.folderId,
        tagIds: form.tagIds,
        isFavorite: false,
        notes: form.notes,
        data: form.data,
      } as any)
      ElMessage.success('创建成功')
    }
    emit('saved')
  } catch (error) {
    ElMessage.error('保存失败')
  } finally {
    saving.value = false
  }
}

// 关闭时重置表单
const handleClose = () => {
  formRef.value?.resetFields()
}
</script>

<style lang="scss" scoped>
.record-form {
  max-height: 60vh;
  overflow-y: auto;
  padding-right: 10px;
}

.type-option {
  display: flex;
  align-items: center;
  gap: 8px;

  .el-icon {
    font-size: 16px;
  }
}

.tag-option {
  display: flex;
  align-items: center;
  gap: 8px;
}

.tag-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
}

.code-editor-wrapper {
  width: 100%;
  height: 200px;
  border: 1px solid var(--border-color);
  border-radius: var(--border-radius-small);
  overflow: hidden;
}

:deep(.el-divider__text) {
  font-size: 13px;
  color: var(--text-color-secondary);
}
</style>
