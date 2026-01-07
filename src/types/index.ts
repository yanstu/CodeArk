// 记录类型枚举
export enum RecordType {
  Server = 'server',          // 服务器凭证
  Database = 'database',      // 数据库连接
  ApiKey = 'api_key',         // API密钥
  WebUrl = 'web_url',         // 访问地址
  CodeSnippet = 'code_snippet', // 代码片段
  Command = 'command',        // 常用命令
  EnvVar = 'env_var',         // 环境变量
  Software = 'software',      // 软件配置
  GitRepo = 'git_repo',       // Git仓库
  Docker = 'docker',          // Docker配置
  Certificate = 'certificate', // 证书信息
  Regex = 'regex',            // 正则表达式
  SqlQuery = 'sql_query',     // SQL语句
  Network = 'network',        // 网络配置
  Note = 'note',              // 通用笔记
}

// 记录类型配置
export interface RecordTypeConfig {
  type: RecordType
  name: string
  icon: string
  color: string
  description: string
}

// 记录类型配置映射
export const RECORD_TYPE_CONFIG: { [key in RecordType]: RecordTypeConfig } = {
  [RecordType.Server]: {
    type: RecordType.Server,
    name: '服务器',
    icon: 'Monitor',
    color: '#409EFF',
    description: 'SSH/RDP/VNC等服务器连接信息',
  },
  [RecordType.Database]: {
    type: RecordType.Database,
    name: '数据库',
    icon: 'Coin',
    color: '#67C23A',
    description: 'MySQL/PostgreSQL/MongoDB等数据库连接',
  },
  [RecordType.ApiKey]: {
    type: RecordType.ApiKey,
    name: 'API密钥',
    icon: 'Key',
    color: '#E6A23C',
    description: '第三方服务的API Key和Token',
  },
  [RecordType.WebUrl]: {
    type: RecordType.WebUrl,
    name: '访问地址',
    icon: 'Link',
    color: '#909399',
    description: '后台管理系统、控制台等URL',
  },
  [RecordType.CodeSnippet]: {
    type: RecordType.CodeSnippet,
    name: '代码片段',
    icon: 'Document',
    color: '#F56C6C',
    description: '常用代码模板和片段收藏',
  },
  [RecordType.Command]: {
    type: RecordType.Command,
    name: '常用命令',
    icon: 'Promotion',
    color: '#00BCD4',
    description: 'Shell/Git/Docker等命令收藏',
  },
  [RecordType.EnvVar]: {
    type: RecordType.EnvVar,
    name: '环境变量',
    icon: 'Setting',
    color: '#9C27B0',
    description: '项目环境变量配置管理',
  },
  [RecordType.Software]: {
    type: RecordType.Software,
    name: '软件配置',
    icon: 'Box',
    color: '#795548',
    description: '软件安装路径和许可证管理',
  },
  [RecordType.GitRepo]: {
    type: RecordType.GitRepo,
    name: 'Git仓库',
    icon: 'FolderOpened',
    color: '#FF5722',
    description: '代码仓库地址和部署密钥',
  },
  [RecordType.Docker]: {
    type: RecordType.Docker,
    name: 'Docker',
    icon: 'Ship',
    color: '#2196F3',
    description: 'Docker镜像和容器配置',
  },
  [RecordType.Certificate]: {
    type: RecordType.Certificate,
    name: '证书信息',
    icon: 'Medal',
    color: '#4CAF50',
    description: 'SSL/TLS证书信息管理',
  },
  [RecordType.Regex]: {
    type: RecordType.Regex,
    name: '正则表达式',
    icon: 'Search',
    color: '#FF9800',
    description: '常用正则表达式收藏',
  },
  [RecordType.SqlQuery]: {
    type: RecordType.SqlQuery,
    name: 'SQL语句',
    icon: 'DataAnalysis',
    color: '#3F51B5',
    description: '常用SQL语句收藏',
  },
  [RecordType.Network]: {
    type: RecordType.Network,
    name: '网络配置',
    icon: 'Connection',
    color: '#607D8B',
    description: 'IP段、端口映射、防火墙规则',
  },
  [RecordType.Note]: {
    type: RecordType.Note,
    name: '笔记',
    icon: 'Notebook',
    color: '#9E9E9E',
    description: '自由格式技术笔记',
  },
}

// 基础记录接口
export interface BaseRecord {
  id: string
  type: RecordType
  name: string
  folderId?: string
  tagIds: string[]
  isFavorite: boolean
  createdAt: number
  updatedAt: number
  notes?: string
}

// 服务器记录
export interface ServerRecord extends BaseRecord {
  type: RecordType.Server
  data: {
    host: string
    port: number
    protocol: 'ssh' | 'rdp' | 'vnc' | 'telnet' | 'other'
    username: string
    password: string
    privateKey?: string
    passphrase?: string
  }
}

// 数据库记录
export interface DatabaseRecord extends BaseRecord {
  type: RecordType.Database
  data: {
    dbType: 'mysql' | 'postgresql' | 'mongodb' | 'redis' | 'sqlserver' | 'oracle' | 'sqlite' | 'other'
    host: string
    port: number
    username: string
    password: string
    database: string
    connectionString?: string
  }
}

// API密钥记录
export interface ApiKeyRecord extends BaseRecord {
  type: RecordType.ApiKey
  data: {
    provider: string
    apiKey: string
    secretKey?: string
    accessToken?: string
    expiresAt?: number
    docUrl?: string
  }
}

// 访问地址记录
export interface WebUrlRecord extends BaseRecord {
  type: RecordType.WebUrl
  data: {
    url: string
    username?: string
    password?: string
    description?: string
  }
}

// 代码片段记录
export interface CodeSnippetRecord extends BaseRecord {
  type: RecordType.CodeSnippet
  data: {
    language: string
    code: string
    description?: string
  }
}

// 常用命令记录
export interface CommandRecord extends BaseRecord {
  type: RecordType.Command
  data: {
    command: string
    description?: string
    params?: string
    platform?: 'windows' | 'linux' | 'macos' | 'all'
  }
}

// 环境变量记录
export interface EnvVarRecord extends BaseRecord {
  type: RecordType.EnvVar
  data: {
    projectName: string
    environment: 'development' | 'testing' | 'staging' | 'production'
    variables: Array<{ key: string; value: string }>
  }
}

// 软件配置记录
export interface SoftwareRecord extends BaseRecord {
  type: RecordType.Software
  data: {
    softwareName: string
    version?: string
    installPath?: string
    configPath?: string
    licenseKey?: string
    description?: string
  }
}

// Git仓库记录
export interface GitRepoRecord extends BaseRecord {
  type: RecordType.GitRepo
  data: {
    repoUrl: string
    defaultBranch?: string
    deployKey?: string
    cloneCommand?: string
    description?: string
  }
}

// Docker配置记录
export interface DockerRecord extends BaseRecord {
  type: RecordType.Docker
  data: {
    imageName: string
    containerConfig?: string
    dockerCompose?: string
    runCommand?: string
    description?: string
  }
}

// 证书信息记录
export interface CertificateRecord extends BaseRecord {
  type: RecordType.Certificate
  data: {
    domain: string
    certType: 'ssl' | 'tls' | 'code_signing' | 'other'
    issuer?: string
    expiresAt?: number
    certPath?: string
    keyPath?: string
    description?: string
  }
}

// 正则表达式记录
export interface RegexRecord extends BaseRecord {
  type: RecordType.Regex
  data: {
    pattern: string
    flags?: string
    testString?: string
    description?: string
  }
}

// SQL语句记录
export interface SqlQueryRecord extends BaseRecord {
  type: RecordType.SqlQuery
  data: {
    dbType: 'mysql' | 'postgresql' | 'sqlserver' | 'oracle' | 'sqlite' | 'other'
    query: string
    description?: string
  }
}

// 网络配置记录
export interface NetworkRecord extends BaseRecord {
  type: RecordType.Network
  data: {
    ipRange?: string
    portMappings?: string
    firewallRules?: string
    topology?: string
    description?: string
  }
}

// 笔记记录
export interface NoteRecord extends BaseRecord {
  type: RecordType.Note
  data: {
    content: string
  }
}

// 联合类型
export type Record =
  | ServerRecord
  | DatabaseRecord
  | ApiKeyRecord
  | WebUrlRecord
  | CodeSnippetRecord
  | CommandRecord
  | EnvVarRecord
  | SoftwareRecord
  | GitRepoRecord
  | DockerRecord
  | CertificateRecord
  | RegexRecord
  | SqlQueryRecord
  | NetworkRecord
  | NoteRecord

// 文件夹
export interface Folder {
  id: string
  name: string
  parentId?: string
  icon?: string
  color?: string
  sortOrder: number
  createdAt: number
  updatedAt: number
}

// 带子文件夹的树形文件夹结构
export interface FolderTreeNode extends Folder {
  children: FolderTreeNode[]
}

// 标签
export interface Tag {
  id: string
  name: string
  color: string
  sortOrder: number
  createdAt: number
}

// 应用设置
export interface AppSettings {
  autoLock: boolean
  autoLockTime: number // 分钟
  clipboardClearTime: number // 秒
  showPasswordByDefault: boolean
  defaultPasswordLength: number
  passwordChars: {
    uppercase: boolean
    lowercase: boolean
    numbers: boolean
    symbols: boolean
  }
}

// 更新检查结果
export interface UpdateCheckResult {
  has_update: boolean
  version?: string
  download_url?: string
  release_notes?: string
  publish_date?: string
}

// 下载进度
export interface DownloadProgress {
  downloaded: number
  total: number
  percentage: number
  speed: string
}

// 更新配置
export interface UpdateConfig {
  checkOnStartup: boolean
  updateUrl: string
  ignoredVersion?: string
}
