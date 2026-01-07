import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type { UpdateCheckResult, DownloadProgress } from '@/types'

export class UpdateService {
  private static updateListener: UnlistenFn | null = null
  private static updateCallback: ((result: UpdateCheckResult) => void) | null = null

  /**
   * 设置更新回调函数
   */
  static setUpdateCallback(callback: (result: UpdateCheckResult) => void) {
    this.updateCallback = callback
  }

  /**
   * 初始化更新监听器
   */
  static async initUpdateListener() {
    if (this.updateListener) return

    this.updateListener = await listen<UpdateCheckResult>(
      'update-available',
      async (event) => {
        const result = event.payload
        if (result && result.has_update) {
          if (this.updateCallback) {
            this.updateCallback(result)
          }
        }
      }
    )
  }

  /**
   * 销毁更新监听器
   */
  static destroyUpdateListener() {
    if (this.updateListener) {
      this.updateListener()
      this.updateListener = null
    }
  }

  /**
   * 检查更新
   */
  static async checkForUpdate(): Promise<UpdateCheckResult> {
    try {
      const result = await invoke<UpdateCheckResult>('check_for_update')
      return result
    } catch (error) {
      console.error('检查更新失败:', error)
      throw error
    }
  }

  /**
   * 下载更新
   * @param url 下载地址
   * @param onProgress 进度回调
   */
  static async downloadUpdate(url: string, onProgress?: (progress: DownloadProgress) => void): Promise<string> {
    let progressListener: UnlistenFn | null = null

    try {
      // 监听下载进度
      if (onProgress) {
        progressListener = await listen<DownloadProgress>('download-progress', (event) => {
          onProgress(event.payload)
        })
      }

      // 执行下载
      const filePath = await invoke<string>('download_update', { url })
      return filePath
    } finally {
      if (progressListener) {
        progressListener()
      }
    }
  }

  /**
   * 取消下载
   */
  static async cancelDownload(): Promise<void> {
    await invoke('cancel_download')
  }

  /**
   * 检查文件是否已下载
   */
  static async isUpdateDownloaded(url: string): Promise<string | null> {
    try {
      const result = await invoke<string | null>('is_update_downloaded', { url })
      return result
    } catch {
      return null
    }
  }

  /**
   * 获取文件信息
   */
  static async getFileInfo(url: string): Promise<{ size: number }> {
    return await invoke<{ size: number }>('get_file_info', { url })
  }

  /**
   * 打开安装包
   */
  static async openInstaller(filePath: string): Promise<void> {
    await invoke('open_installer', { filePath })
  }

  /**
   * 忽略版本
   */
  static async ignoreVersion(version: string): Promise<void> {
    await invoke('ignore_version', { version })
  }

  /**
   * 退出应用
   */
  static async exitApp(): Promise<void> {
    await invoke('exit_app')
  }
}
