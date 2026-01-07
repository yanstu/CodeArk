#!/usr/bin/env node
/**
 * 版本发布脚本
 * 用于一键修改版本号并打包
 *
 * 使用方式:
 * - npm run release          # 交互式选择版本类型
 * - npm run release patch    # 补丁版本 1.0.0 -> 1.0.1
 * - npm run release minor    # 次版本 1.0.0 -> 1.1.0
 * - npm run release major    # 主版本 1.0.0 -> 2.0.0
 * - npm run release 1.2.3    # 指定版本号
 */

import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import { execSync } from 'child_process'
import readline from 'readline'

const __filename = fileURLToPath(import.meta.url)
const __dirname = path.dirname(__filename)
const rootDir = path.resolve(__dirname, '..')

// 文件路径
const packageJsonPath = path.join(rootDir, 'package.json')
const tauriConfPath = path.join(rootDir, 'src-tauri', 'tauri.conf.json')
const cargoTomlPath = path.join(rootDir, 'src-tauri', 'Cargo.toml')

// 颜色输出
const colors = {
  reset: '\x1b[0m',
  green: '\x1b[32m',
  yellow: '\x1b[33m',
  blue: '\x1b[34m',
  red: '\x1b[31m',
  cyan: '\x1b[36m',
}

function log(message, color = 'reset') {
  console.log(`${colors[color]}${message}${colors.reset}`)
}

// 读取当前版本
function getCurrentVersion() {
  const packageJson = JSON.parse(fs.readFileSync(packageJsonPath, 'utf-8'))
  return packageJson.version
}

// 解析版本号
function parseVersion(version) {
  const parts = version.split('.').map(Number)
  return {
    major: parts[0] || 0,
    minor: parts[1] || 0,
    patch: parts[2] || 0,
  }
}

// 递增版本号
function incrementVersion(currentVersion, type) {
  const { major, minor, patch } = parseVersion(currentVersion)

  switch (type) {
    case 'major':
      return `${major + 1}.0.0`
    case 'minor':
      return `${major}.${minor + 1}.0`
    case 'patch':
      return `${major}.${minor}.${patch + 1}`
    default:
      // 如果是自定义版本号，验证格式
      if (/^\d+\.\d+\.\d+$/.test(type)) {
        return type
      }
      throw new Error(`无效的版本号格式: ${type}`)
  }
}

// 更新 package.json
function updatePackageJson(newVersion) {
  const content = JSON.parse(fs.readFileSync(packageJsonPath, 'utf-8'))
  content.version = newVersion
  fs.writeFileSync(packageJsonPath, JSON.stringify(content, null, 2) + '\n')
  log(`  ✓ package.json`, 'green')
}

// 更新 tauri.conf.json
function updateTauriConf(newVersion) {
  const content = JSON.parse(fs.readFileSync(tauriConfPath, 'utf-8'))
  content.version = newVersion
  fs.writeFileSync(tauriConfPath, JSON.stringify(content, null, 2) + '\n')
  log(`  ✓ tauri.conf.json`, 'green')
}

// 更新 Cargo.toml
function updateCargoToml(newVersion) {
  let content = fs.readFileSync(cargoTomlPath, 'utf-8')
  content = content.replace(
    /^version\s*=\s*"[^"]*"/m,
    `version = "${newVersion}"`
  )
  fs.writeFileSync(cargoTomlPath, content)
  log(`  ✓ Cargo.toml`, 'green')
}

// 交互式选择版本类型
async function selectVersionType(currentVersion) {
  const { major, minor, patch } = parseVersion(currentVersion)

  const patchVersion = `${major}.${minor}.${patch + 1}`
  const minorVersion = `${major}.${minor + 1}.0`
  const majorVersion = `${major + 1}.0.0`

  console.log('')
  log('请选择版本类型:', 'cyan')
  console.log('')
  log(`  1. patch  (${currentVersion} -> ${patchVersion})  - 修复 bug`, 'yellow')
  log(`  2. minor  (${currentVersion} -> ${minorVersion})  - 新功能`, 'yellow')
  log(`  3. major  (${currentVersion} -> ${majorVersion})  - 重大更新`, 'yellow')
  log(`  4. 自定义版本号`, 'yellow')
  log(`  5. 取消`, 'yellow')
  console.log('')

  const rl = readline.createInterface({
    input: process.stdin,
    output: process.stdout,
  })

  return new Promise((resolve) => {
    rl.question('请输入选项 (1-5): ', async (answer) => {
      rl.close()

      switch (answer.trim()) {
        case '1':
          resolve('patch')
          break
        case '2':
          resolve('minor')
          break
        case '3':
          resolve('major')
          break
        case '4':
          const customRl = readline.createInterface({
            input: process.stdin,
            output: process.stdout,
          })
          customRl.question('请输入版本号 (例如 1.2.3): ', (customVersion) => {
            customRl.close()
            resolve(customVersion.trim())
          })
          break
        case '5':
        default:
          resolve(null)
          break
      }
    })
  })
}

// 执行打包
function runBuild() {
  log('\n开始打包...', 'cyan')
  console.log('')

  try {
    execSync('npm run tauri build', {
      cwd: rootDir,
      stdio: 'inherit',
    })
    return true
  } catch (error) {
    log('\n打包失败!', 'red')
    return false
  }
}

// 主函数
async function main() {
  console.log('')
  log('╔═══════════════════════════════════════╗', 'blue')
  log('║       方舟笔记 - 版本发布工具         ║', 'blue')
  log('╚═══════════════════════════════════════╝', 'blue')

  const currentVersion = getCurrentVersion()
  log(`\n当前版本: v${currentVersion}`, 'cyan')

  // 获取版本类型
  let versionType = process.argv[2]

  if (!versionType) {
    // 交互式选择
    versionType = await selectVersionType(currentVersion)
    if (!versionType) {
      log('\n已取消发布', 'yellow')
      process.exit(0)
    }
  }

  // 计算新版本号
  let newVersion
  try {
    newVersion = incrementVersion(currentVersion, versionType)
  } catch (error) {
    log(`\n错误: ${error.message}`, 'red')
    process.exit(1)
  }

  log(`\n新版本: v${newVersion}`, 'green')

  // 确认
  if (!process.argv[2]) {
    const rl = readline.createInterface({
      input: process.stdin,
      output: process.stdout,
    })

    const confirmed = await new Promise((resolve) => {
      rl.question('\n确认发布? (y/n): ', (answer) => {
        rl.close()
        resolve(answer.toLowerCase() === 'y')
      })
    })

    if (!confirmed) {
      log('\n已取消发布', 'yellow')
      process.exit(0)
    }
  }

  // 更新版本号
  log('\n正在更新版本号...', 'cyan')
  updatePackageJson(newVersion)
  updateTauriConf(newVersion)
  updateCargoToml(newVersion)

  log('\n版本号更新完成!', 'green')

  // 询问是否打包
  const rl = readline.createInterface({
    input: process.stdin,
    output: process.stdout,
  })

  const shouldBuild = await new Promise((resolve) => {
    rl.question('\n是否立即打包? (y/n): ', (answer) => {
      rl.close()
      resolve(answer.toLowerCase() === 'y')
    })
  })

  if (shouldBuild) {
    const success = runBuild()
    if (success) {
      log('\n╔═══════════════════════════════════════╗', 'green')
      log('║           发布完成!                    ║', 'green')
      log('╚═══════════════════════════════════════╝', 'green')
      log(`\n版本: v${newVersion}`, 'cyan')
      log(`安装包位置: src-tauri/target/release/bundle/nsis/`, 'cyan')
    }
  } else {
    log('\n版本号已更新，可稍后运行 npm run tauri build 打包', 'yellow')
  }

  console.log('')
}

main().catch((error) => {
  log(`\n错误: ${error.message}`, 'red')
  process.exit(1)
})
