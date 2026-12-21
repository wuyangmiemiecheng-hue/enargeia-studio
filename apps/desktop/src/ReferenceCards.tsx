import { useState } from 'react'
import {
  GlassDropdownMenu as Menu,
  GlassDropdownMenuContent as Content,
  GlassDropdownMenuItem as Item,
  GlassDropdownMenuTrigger as Trigger,
} from '@/components/liquid-glass/glass-dropdown-menu'
import { run, wb, t } from './core'
import { Thumb, preview, label } from './assets'
import { B, IB, I, Drop } from './ui'
import { cancelImport, files, identity, previous, progressOf, remove, retry } from './references'
import type { Attachment, ManagedReference, Reply, ReferenceRead } from './types'
import './references.css'

export function AddMenu() {
  const history = previous(wb.chat)
  const title = t('添加素材', 'Add files')
  return (
    <Menu>
      <Trigger
        aria-label={title}
        title={title}
        disabled={!wb.chatProject || wb.pending}
        className="!w-10 !px-0"
      >
        <I n="plus" />
      </Trigger>
      <Content side="top" align="start">
        <Item onSelect={() => run(files())}>
          <I n="plus" />
          {t('选择文件', 'Choose files')}
        </Item>
        <Item onSelect={() => run(files(undefined, true))}>
          <I n="folder" />
          {t('选择文件夹', 'Choose folders')}
        </Item>
        {!!history.length && (
          <Item
            onSelect={() => {
              for (const file of history) {
                if (!wb.chat.assets.some((a) => identity(a) === identity(file)))
                  wb.chat.assets.push(structuredClone(file))
              }
              wb.update()
            }}
          >
            <I n="undo" />
            {t('沿用上次附件', 'Reuse previous attachments')} · {history.length}
          </Item>
        )}
      </Content>
    </Menu>
  )
}

export function sizeLabel(bytes: number) {
  const unit = Math.min(3, Math.floor(Math.log2(Math.max(1, bytes)) / 10))
  return (bytes / 1024 ** unit).toFixed(unit ? 1 : 0) + ' ' + ['B', 'KiB', 'MiB', 'GiB'][unit]
}

export function formatLabel(ref: ManagedReference) {
  const format =
    ref.kind === 'folder'
      ? t('文件夹', 'Folder')
      : ref.format === 'empty'
        ? t('空文件', 'Empty')
        : ref.format === 'binary'
          ? t('二进制', 'Binary')
          : ref.format?.toUpperCase()
  return [
    format,
    ref.size != null && sizeLabel(ref.size),
    ref.kind &&
      ref.kind !== 'file' &&
      ref.count != null &&
      ref.count - ref.excluded.length + '/' + ref.count + t(' 项', ' items'),
    ref.excluded.length > 0 && t('已排除 ', 'Excluded ') + ref.excluded.length,
  ]
    .filter(Boolean)
    .join(' · ')
}

function readLabel(status: ReferenceRead['status']) {
  return {
    provided: t('已提供内容', 'Content provided'),
    partial: t('部分读取', 'Partial read'),
    unparsed: t('未解析', 'Unparsed'),
    error: t('读取或解析失败', 'Read or parse failed'),
  }[status]
}

function stateLabel(ref: ManagedReference, reads?: ReferenceRead[]) {
  if (ref.state === 'ready') {
    if (!ref.count) return t('空分组，请选择其他文件', 'Empty group. Choose other files.')
    if (!reads?.length) return t('已引用', 'Attached')
    if (reads.every((r) => r.status === 'error')) return readLabel('error')
    if (reads.every((r) => r.status === 'unparsed')) return readLabel('unparsed')
    const covered = new Set(reads.filter((r) => r.status === 'provided').map((r) => r.member))
    return covered.size >= (ref.count ?? 1) - ref.excluded.length
      ? readLabel('provided')
      : readLabel('partial')
  }
  const p = progressOf(ref)
  return {
    queued: t('排队中', 'Queued'),
    importing:
      t('导入中', 'Importing') + (p ? ' · ' + sizeLabel(p.bytes) + (p.count ? ' · ' + p.count : '') : ''),
    changing: t('保存范围中', 'Saving scope'),
    cancelled: t('已取消', 'Cancelled'),
    failed: t('导入失败', 'Import failed'),
    revoked: t('已撤销', 'Revoked'),
  }[ref.state]
}

const roles = ['reference', 'primary', 'detail', 'start', 'via', 'end', 'view']
function roleNames() {
  return [
    t('参考', 'Reference'),
    t('主图', 'Primary'),
    t('补充', 'Detail'),
    t('首帧', 'Start'),
    t('中间', 'Via'),
    t('尾帧', 'End'),
    t('视图', 'View'),
  ]
}
function Role({ file }: { file: Attachment }) {
  return (
    <Drop
      label={roleNames()[roles.indexOf(file.role)] || file.role}
      items={[...roleNames(), t('上移', 'Move up'), t('下移', 'Move down')]}
      choose={(index) => {
        const list = wb.chat.assets
        const i = list.indexOf(file)
        if (i < 0) return
        if (index < roles.length) file.role = roles[index]
        else {
          const j = i + (index === roles.length ? -1 : 1)
          if (list[j]) [list[i], list[j]] = [list[j], list[i]]
        }
        wb.update()
      }}
    />
  )
}

type ListProps = { assets: Attachment[]; edit?: boolean; reply?: Reply }
export function AttachmentList({ assets, edit, reply }: ListProps) {
  const [expanded, expand] = useState(false)
  const [marked, mark] = useState<Attachment[]>([])
  const selected = marked.filter((f) => assets.includes(f))
  const many = assets.length > 4
  const compact = many && !expanded
  const active = assets.filter((a) => a.reference && ['queued', 'importing'].includes(a.reference.state))
  const errors = assets.filter(
    (a) => a.reference && ['failed', 'cancelled', 'revoked'].includes(a.reference.state),
  )
  const count = assets.length
  const all = selected.length === count
  if (!count) return null
  // Keep individual errors visible in collapsed batches. Limit automatic
  // thumbnail decoding and mounted glass controls in long conversations.
  const visible = compact ? (errors.length ? errors.slice(0, 2) : assets.slice(0, 1)) : assets
  return (
    <>
      {(many || (edit && count > 1)) && (
        <div className="ref-batch">
          {edit && (
            <input
              type="checkbox"
              aria-label={t('全选引用', 'Select all attachments')}
              checked={all}
              onChange={() => mark(all ? [] : [...assets])}
            />
          )}
          {many ? (
            <button type="button" onClick={() => expand(!expanded)} aria-expanded={expanded}>
              <I n={expanded ? 'down' : 'right'} />
              {active.length ? count - active.length - errors.length + '/' : ''}
              {count} {t('项', 'items')}
              {!!errors.length && (
                <span className="error">
                  {errors.length} {t('待处理', 'need review')}
                </span>
              )}
            </button>
          ) : (
            <small>
              {count} {t('项', 'items')}
            </small>
          )}
          <span className="flex-1" />
          {edit && !!active.length && (
            <IB
              small
              n="stop"
              label={t('取消全部导入', 'Cancel all imports')}
              onClick={() => active.forEach(cancelImport)}
            />
          )}
          {edit && !!selected.length && (
            <B
              small
              click={() => {
                remove(selected)
                mark([])
              }}
            >
              {t('移除', 'Remove')} · {selected.length}
            </B>
          )}
        </div>
      )}
      {visible.map((file, index) => {
        const ref = file.reference
        const duplicate = file.hash && assets.some((o) => o.name === file.name && file.hash !== o.hash)
        const display = label(file) + (duplicate ? ' · ' + file.hash!.slice(0, 8) : '')
        const checked = selected.includes(file)
        const busy = ref?.state === 'importing' || ref?.state === 'queued'
        const failed = ref && errors.includes(file)
        const open = !ref || ref.state === 'ready'
        const status =
          ref &&
          stateLabel(
            ref,
            reply?.reads?.filter((r) => r.refId === ref.refId),
          )
        return (
          <div
            className={'attachment' + (ref ? ' ref-card' : '')}
            key={ref?.refId || file.path + index}
            data-reference-state={ref?.state}
            data-ref-id={ref?.refId}
          >
            {edit && count > 1 && (
              <input
                type="checkbox"
                aria-label={t('选择 ', 'Select ') + display}
                checked={checked}
                onChange={() => mark(checked ? selected.filter((a) => a !== file) : [...selected, file])}
              />
            )}
            <button
              type="button"
              className="ref-open"
              title={display}
              disabled={!open}
              onClick={() => preview(file)}
            >
              {file.image && (!many || index < 4) ? (
                <Thumb file={file} />
              ) : (
                <I n={ref?.kind === 'folder' || ref?.kind === 'archive' ? 'folder' : 'link'} />
              )}
              <span className="min-w-0">
                <span className="block truncate">{display}</span>
                {ref && (
                  <small className={failed ? 'error' : ''}>
                    {formatLabel(ref)}{' '}
                    <span className="ref-status">{status}</span>
                  </small>
                )}
              </span>
            </button>
            {!edit && !ref && <small>{roleNames()[roles.indexOf(file.role)]}</small>}
            {edit && (!ref || (open && file.image)) && <Role file={file} />}
            {edit && busy && (
              <IB small n="stop" label={t('取消导入', 'Cancel import')} onClick={() => cancelImport(file)} />
            )}
            {edit && (
              <IB
                small
                n="cross"
                label={t('移除引用', 'Remove attachment')}
                disabled={ref?.state === 'changing'}
                onClick={() => remove([file])}
              />
            )}
            {ref && (failed || ref.error || ref.warning || ref.sensitive) && (
              <div className="ref-alert">
                {ref.error && (
                  <span role="alert" className="error">
                    {ref.error}
                  </span>
                )}
                {ref.warning && <span>{ref.warning}</span>}
                {ref.sensitive && (
                  <span>{t('检测到敏感内容，请核对范围', 'Sensitive content. Review selection.')}</span>
                )}
                {edit && failed && (
                  <div className="row gap-2 flex-wrap">
                    <B small click={() => run(retry(file))}>
                      {t('重试', 'Retry')}
                    </B>
                    <Drop
                      label={t('重新定位', 'Locate')}
                      items={[t('文件', 'File'), t('文件夹', 'Folder')]}
                      choose={(i) => run(retry(file, true, i === 1))}
                    />
                  </div>
                )}
              </div>
            )}
          </div>
        )
      })}
    </>
  )
}

export function Sources({ assets, reply }: ListProps) {
  const progress = reply?.referenceProgress
  const reads = reply?.reads ?? []
  const covered = new Set(
    reads
      .filter((r) => r.status === 'provided' || r.status === 'partial')
      .map((r) => r.refId + '/' + r.member),
  )
  const expected = assets.reduce(
    (sum, a) => sum + (a.reference ? (a.reference.count ?? 0) - a.reference.excluded.length : 0),
    0,
  )
  if (!expected && !progress && !reads.length) return null
  return (
    <div className="ref-sources">
      {progress && reply?.state === 'running' && (
        <div className="row gap-2" role="status">
          <progress max={Math.max(1, progress.total)} value={progress.done} />
          {t('附件处理', 'Processing')} {progress.done}/{progress.total}
        </div>
      )}
      {!reads.length && reply?.state === 'done' && <small>{t('没有读取记录', 'No recorded reads')}</small>}
      {!!reads.length && (
        <details open={reads.length <= 5}>
          <summary>
            {t('文件来源', 'File sources')} · {covered.size}/{expected}
            {covered.size < expected && ' · ' + t('未读取 ', 'Unread ') + (expected - covered.size)}
          </summary>
          {reads.map((r, i) => {
            const file = assets.find((a) => a.reference?.refId === r.refId)
            return (
              <button
                type="button"
                key={i}
                disabled={file?.reference?.state !== 'ready'}
                data-read-status={r.status}
                onClick={() => file && preview(file, r.member, r.detail)}
              >
                <span>
                  {file?.reference?.kind !== 'file' && file?.name ? file.name + ' / ' : ''}
                  {r.name}
                </span>
                <small>
                  {'#' + (r.file || r.member) + ' · '}
                  {readLabel(r.status)}
                  {r.detail && ' · ' + r.detail}
                </small>
              </button>
            )
          })}
        </details>
      )}
    </div>
  )
}

export function SendScope({ assets }: ListProps) {
  const managed = assets.filter((f) => f.reference)
  const sensitive = managed.some((f) => f.reference?.sensitive)
  const rows = assets.map((v, i) => (
    <small key={i} className="block wrap-anywhere">
      {i + 1}. {label(v)} · {roleNames()[roles.indexOf(v.role)] || v.role} ·{' '}
      {v.reference ? formatLabel(v.reference) : v.image ? t('图片', 'Image') : t('文本', 'Text')}
      {v.hash && ' · ' + v.hash.slice(0, 8)}
      {v.reference?.sensitive && ' · ' + t('含敏感项', 'Contains sensitive items')}
      {v.reference?.warning && ' · ' + v.reference.warning}
    </small>
  ))
  return managed.length ? (
    <div className="tip ref-grant">
      <b>
        {t('本次授权', 'This request')} · {managed.length} {t('份托管副本', 'managed copies')}
      </b>
      <p>
        {t(
          'Agent 可读取所选内容，包括原始字节。排除项不可读。请在草稿中调整。',
          'The agent can read selected content, including raw bytes. Exclusions are blocked. Edit the scope in your draft.',
        )}
      </p>
      {sensitive && (
        <p role="alert" className="error">
          {t('检测到敏感项，请先核对勾选范围。', 'Sensitive items detected. Check the selection first.')}
        </p>
      )}
      {rows.length <= 8 ? (
        rows
      ) : (
        <details>
          <summary>
            {t('查看全部', 'Show all')} · {rows.length}
          </summary>
          {rows}
        </details>
      )}
    </div>
  ) : (
    <>{rows}</>
  )
}
