import { rpc, run, t, useWorkbench } from './core'
import { B } from './ui'

function failureMessage(reason: string) {
  switch (reason) {
    case 'release-assets':
      return t('Windows x64 安装包或校验文件还未就绪，请稍后重试。', 'The Windows x64 installer or checksum is missing. Try again later.')
    case 'release-limit':
      return t('GitHub 暂时限制了请求，请稍后重试。', 'GitHub is limiting requests. Try again later.')
    case 'release-missing':
      return t('暂未找到正式版，请稍后重试。', 'No stable release was found. Try again later.')
    case 'release-invalid':
      return t('无法识别版本信息，请查看官方发布页。', 'Unexpected release data. Review the official release page.')
    case 'release-network':
      return t('无法连接 GitHub，请检查网络后重试。', 'Could not reach GitHub. Check your connection and retry.')
    default:
      return t('检查失败，请检查网络或签名更新源配置。', 'Check failed. Verify the network or signed update configuration.')
  }
}

export function Updates() {
  const wb = useWorkbench()
  const { release, looking, updateError } = wb
  const manual = release?.channel === 'github'
  const githubError = updateError.startsWith('release-')
  const status = () => {
    if (looking) {
      return release?.channel === 'signed' && release.available
        ? t('正在下载并验证签名…', 'Downloading and verifying the signature…')
        : t('正在检查…', 'Checking…')
    }
    if (updateError) return failureMessage(updateError)
    if (!release) return t('手动检查正式版，检查时不会下载安装包。', 'Check for stable releases without downloading an installer.')
    if (release.available) return t('发现新版本', 'Update available') + ' · ' + release.version
    if (release.ahead) return t('当前版本高于公开版', 'Installed version is newer than the public release') + ' · ' + release.version
    return t('已是最新版本', 'Up to date') + (release.version ? ' · ' + release.version : '')
  }
  return (
    <>
      <h3>{t('显境更新', 'Enargeia updates')}</h3>
      <div className="tip" role="status" aria-live="polite">
        {(manual || githubError) && <div>GitHub Releases · Windows x64</div>}
        {status()}
        {manual && release.available && (
          <p>{t('请在官方发布页下载并核对校验值，保存工程并退出后再安装。', 'Verify the download on the release page. Save your project and quit before installing.')}</p>
        )}
        {release?.channel === 'signed' && release.available && release.notes && <p>{release.notes}</p>}
      </div>
      <div className="row gap-2 flex-wrap">
        <B small primary={!release?.available} disabled={looking} click={() => run(wb.checkUpdate())}>
          {updateError ? t('重新检查', 'Retry') : t('检查更新', 'Check for updates')}
        </B>
        {(manual || githubError) && (
          <B small primary={!!release?.available} disabled={looking}
             click={() => run(rpc('open_release', { version: release?.version ?? '' }))}>
            {t('打开官方发布页', 'Open release page')} ↗
          </B>
        )}
        {release?.channel === 'signed' && release.available && (
          wb.project ? (
            <B small disabled={looking} click={() => run(wb.requestExit({ closeOnly: true }))}>
              {t('先关闭工程', 'Close project first')}
            </B>
          ) : (
            <B primary small disabled={looking || wb.pending || wb.streaming || !!wb.activeJobs.length}
              click={() => run(wb.install())}>
              {t('下载安装', 'Download & install')}
            </B>
          )
        )}
      </div>
    </>
  )
}
