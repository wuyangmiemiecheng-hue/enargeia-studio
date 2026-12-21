import { useEffect, useState, type ReactNode } from 'react'
import { run, t, wb } from './core'
import { B, I, Drop } from './ui'
import { AttachmentEditor } from './AttachmentEditor'
import {
  attachImage,
  identity,
  ready,
  revoke,
  retry as relocate,
  inspect,
  selectMembers,
  type Contents,
  type Member,
} from './references'
import { formatLabel, sizeLabel } from './ReferenceCards'
import type { Attachment, ManagedReference } from './types'

type ReadRequest = {
  mode: 'preview' | 'original' | 'search' | 'text' | 'bytes'
  offset?: number
  limit?: number
  page?: number
  query?: string
  line?: number
  lines?: number
  track?: 'audio' | 'subtitles'
  time?: number
}
type ReadResult = {
  format?: string
  text?: string
  hex?: string
  warning?: string
  dataUrl?: string
  audioUrl?: string
  total?: number
  pages?: number
  page?: number
  partial?: boolean
  originalAvailable?: boolean
  original?: boolean
  time?: number
  nextOffset?: number
}

function Reader({ file, member }: { file: Attachment; member: Member }) {
  const ref = file.reference!
  const hint = member.id === wb.refMember ? wb.refDetail || '' : ''
  const requestedPage = /^p\. (\d+)$/.exec(hint)
  const requestedTime = /^([0-9.]+) s$/.exec(hint)
  const requestedRaw = /^(\d+) bytes @ (\d+)$/.exec(hint)
  const [request, requestRead] = useState<ReadRequest>(() => {
    if (requestedPage) return { mode: 'preview', page: Number(requestedPage[1]) }
    if (requestedTime) return { mode: 'preview', time: Number(requestedTime[1]) }
    if (requestedRaw)
      return { mode: 'bytes', offset: Number(requestedRaw[2]), limit: Number(requestedRaw[1]) }
    return { mode: 'preview' }
  })
  const [data, setData] = useState<ReadResult>()
  const [error, fail] = useState('')
  const [query, search] = useState('')
  const [line, fromLine] = useState(1)
  const [offset, seek] = useState(request.offset ?? 0)
  const [length, setLength] = useState(request.limit ?? 64)
  const [page, setPage] = useState(request.page ?? 1)
  const [time, setTime] = useState(request.time ?? 0)
  useEffect(() => {
    let stale = false
    setData(undefined)
    fail('')
    inspect<ReadResult>(ref, 'ref_read', { member: member.id, ...request }).then(
      (result) => {
        if (!stale) setData(result)
      },
      (e) => {
        if (!stale) fail(String(e))
      },
    )
    return () => {
      stale = true
    }
  }, [ref.refId, member.id, request])
  const format = data?.format || member.format
  const media = /^(audio|video|mp4|mkv|mov|webm|mp3|m4a|avi|wav|ogg|flac)$/i.test(format)
  const singleImage = file.image && ref.kind === 'file'
  const original = request.mode === 'original'
  const canViewOriginal = /^(png|jpe?g|webp)$/i.test(format)
  const raw = request.mode === 'bytes'
  const preview = request.mode === 'preview'
  const busy = !data && !error
  const readFrame = () => requestRead({ mode: 'preview', time })
  const next = data?.nextOffset
  return (
    <section className="ref-reader">
      <div className="row flex-wrap gap-2">
        <strong className="wrap-anywhere">{member.name}</strong>
        <small>
          #{member.id} · {sizeLabel(member.size)} · {format.toUpperCase()}
        </small>
        {data?.partial && <small>{t('部分预览', 'Partial preview')}</small>}
      </div>
      <div className="row flex-wrap gap-2">
        <B small disabled={busy} click={() => requestRead({ mode: 'preview' })}>
          {t('预览', 'Preview')}
        </B>
        {canViewOriginal && data?.originalAvailable && (
          <B small disabled={busy || (original && !error)} click={() => requestRead({ mode: 'original' })}>
            {t('原图', 'Original')}
          </B>
        )}
        {!media && !singleImage && !canViewOriginal && (
          <>
            <input
              type="search"
              aria-label={t('搜索正文', 'Search contents')}
              value={query}
              placeholder={t('搜索正文', 'Search contents')}
              onChange={(e) => search(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && !e.nativeEvent.isComposing && query && !busy)
                  requestRead({ mode: 'search', query })
              }}
            />
            <B small disabled={busy || !query} click={() => requestRead({ mode: 'search', query })}>
              {t('搜索', 'Search')}
            </B>
          </>
        )}
        {((data?.pages ?? 0) > 1 || /^(pdf|pptx|xlsx)$/.test(format)) && (
          <>
            <label>
              {format === 'xlsx' ? t('工作表', 'Sheet') : t('页', 'Page')}
              <input
                type="number"
                min={1}
                max={data?.pages}
                value={page}
                onChange={(e) => setPage(Number(e.target.value))}
              />
              {data?.pages && ' / ' + data.pages}
            </label>
            <B small disabled={busy || page < 1} click={() => requestRead({ mode: 'preview', page })}>
              {t('跳转', 'Go')}
            </B>
          </>
        )}
        {media && (
          <>
            <label>
              {t('时间（秒）', 'Seconds')}{' '}
              <input
                type="number"
                min={0}
                step=".01"
                value={time}
                onChange={(e) => setTime(Number(e.target.value))}
              />
            </label>
            <B small disabled={busy || time < 0} click={readFrame}>
              {t('指定时间', 'At time')}
            </B>
            <B
              small
              disabled={busy || time < 0}
              click={() => requestRead({ mode: 'preview', time, track: 'audio' })}
            >
              {t('音轨', 'Audio')}
            </B>
            <B
              small
              disabled={busy || time < 0}
              click={() => requestRead({ mode: 'preview', time, track: 'subtitles' })}
            >
              {t('字幕', 'Subtitles')}
            </B>
          </>
        )}
      </div>
      <details>
        <summary>{t('定位行或读取原始字节', 'Read lines or raw bytes')}</summary>
        <div className="row flex-wrap gap-2">
          <label>
            {t('起始行', 'First line')}{' '}
            <input type="number" min={1} value={line} onChange={(e) => fromLine(Number(e.target.value))} />
          </label>
          <B small disabled={busy || line < 1} click={() => requestRead({ mode: 'text', line, lines: 100 })}>
            {t('读取 100 行', 'Read 100 lines')}
          </B>
          <label>
            {t('偏移', 'Offset')}{' '}
            <input
              type="number"
              min={0}
              max={member.size}
              value={offset}
              onChange={(e) => seek(Number(e.target.value))}
            />
          </label>
          <label>
            {t('字节数', 'Bytes')}{' '}
            <input
              type="number"
              min={1}
              max={65536}
              value={length}
              onChange={(e) => setLength(Number(e.target.value))}
            />
          </label>
          <B
            small
            disabled={busy || offset < 0 || offset > member.size || length < 1 || length > 65536}
            click={() => requestRead({ mode: 'bytes', offset, limit: length })}
          >
            {t('读取字节', 'Read bytes')}
          </B>
        </div>
      </details>
      {busy && <small role="status">{t('正在读取…', 'Reading…')}</small>}
      {error && (
        <p className="error" role="alert">
          {t('预览不可用，可尝试读取字节。', 'Preview unavailable. Try reading raw bytes.')} {error}
        </p>
      )}
      {data?.warning && <small>{data.warning}</small>}
      {data?.dataUrl && original && data.original ? (
        <div className="ref-original" tabIndex={0} aria-label={t('原图', 'Original image')}>
          <img alt={member.name} src={data.dataUrl} />
        </div>
      ) : data?.dataUrl && singleImage && preview ? (
        <AttachmentEditor a={file} source={data.dataUrl} />
      ) : (
        data?.dataUrl && (
          <>
            <img className="ref-preview" alt={member.name} src={data.dataUrl} />
            <B
              small
              click={() => {
                const image = data.dataUrl!
                const suffix = image.startsWith('data:image/jpeg')
                  ? 'jpg'
                  : image.startsWith('data:image/webp')
                    ? 'webp'
                    : 'png'
                const name =
                  member.name.split('/').pop() +
                  (media ? '-' + (data.time ?? 0) + 's' : data.page ? '-p' + data.page : '') +
                  '.' +
                  suffix
                run(attachImage(name, image))
                wb.dialog()
              }}
            >
              {media ? t('将此帧加入草稿', 'Attach this frame') : t('将预览图加入草稿', 'Attach preview')}
            </B>
          </>
        )
      )}
      {data?.audioUrl && <audio controls src={data.audioUrl} />}
      {data?.text && <pre className="tip">{data.text}</pre>}
      {data && request.mode === 'search' && !data.text && <small>{t('无文本结果', 'No text results')}</small>}
      {raw && data?.hex != null && (
        <>
          <small>
            {t('偏移', 'Offset')} {request.offset} · {data.total} B
          </small>
          <pre className="tip">{data.hex || '0 B'}</pre>
        </>
      )}
      {next != null && (
        <B small disabled={busy} click={() => requestRead({ ...request, offset: next, line: undefined })}>
          {t('下一段', 'Next chunk')} · {next}
        </B>
      )}
    </section>
  )
}

// Keep the source order and member IDs. Use a Map for directory names so
// arbitrary user strings never become object keys or executable markup.
type Branch = { members: Member[]; folders: Map<string, Branch> }
const branch = (): Branch => ({ members: [], folders: new Map() })
function tree(items: Member[], leaf: (m: Member) => ReactNode) {
  const root = branch()
  for (const item of items) {
    let node = root
    const parts = item.name.split('/')
    for (const folder of parts.slice(0, -1)) {
      if (!node.folders.has(folder)) node.folders.set(folder, branch())
      node = node.folders.get(folder)!
    }
    node.members.push(item)
  }
  function renderBranch(node: Branch): ReactNode {
    return (
      <>
        {Array.from(node.folders, ([name, child]) => (
          <details key={'d' + name} open>
            <summary>
              <I n="folder" /> {name}
            </summary>
            <div>{renderBranch(child)}</div>
          </details>
        ))}
        {node.members.map(leaf)}
      </>
    )
  }
  return renderBranch(root)
}

function Members({ file, items }: { file: Attachment; items: Member[] }) {
  const ref = file.reference!
  const [filter, search] = useState('')
  const [focus, choose] = useState(wb.refMember)
  const draft = wb.chat.assets.includes(file)
  const disabled = ref.state !== 'ready' || !draft
  const excluded = new Set(ref.excluded)
  const matches = items.filter((item) => item.name.toLowerCase().includes(filter.toLowerCase()))
  const selected =
    matches.find((item) => item.id === focus) || matches.find((item) => !excluded.has(item.id)) || matches[0]
  function select(items: Member[], include: boolean) {
    const next = new Set(excluded)
    for (const m of items) {
      if (include) next.delete(m.id)
      else next.add(m.id)
    }
    run(selectMembers(file, Array.from(next)))
  }
  return (
    <>
      {ref.sensitive && (
        <p role="alert" className="error">
          {t(
            '含敏感项。默认排除，请只勾选可与服务商共享的文件。',
            'Sensitive items are excluded by default. Only select files you can share with the provider.',
          )}
        </p>
      )}
      {(ref.kind !== 'file' || !!ref.sensitive) && (
        <>
          {ref.kind !== 'file' && (
            <div className="row flex-wrap gap-2">
              <input
                type="search"
                aria-label={t('搜索文件路径', 'Search file paths')}
                value={filter}
                placeholder={t('搜索文件路径', 'Search file paths')}
                onChange={(e) => search(e.target.value)}
              />
              <small>
                {matches.length} {t('项', 'items')}
              </small>
              {draft && (
                <>
                  <B
                    small
                    disabled={disabled}
                    click={() =>
                      select(
                        matches.filter((m) => !m.sensitive),
                        true,
                      )
                    }
                  >
                    {t('勾选非敏感项', 'Select non-sensitive')}
                  </B>
                  <B small disabled={disabled} click={() => select(matches, false)}>
                    {t('排除匹配项', 'Exclude matches')}
                  </B>
                </>
              )}
            </div>
          )}
          <div className="ref-tree">
            {tree(matches, (m) => (
              <div key={m.id} className="ref-leaf" data-member={m.id}>
                <input
                  type="checkbox"
                  aria-label={t('授权 ', 'Allow ') + m.name}
                  checked={!excluded.has(m.id)}
                  disabled={disabled}
                  onChange={(e) => select([m], e.target.checked)}
                />
                <button
                  type="button"
                  aria-pressed={m === selected}
                  title={m.name}
                  onClick={() => choose(m.id)}
                >
                  <span>#{m.id}</span>
                  <span className="truncate">{m.name.split('/').pop()}</span>
                  {m.sensitive && <span className="error">{t('敏感', 'Sensitive')}</span>}
                  <small>{sizeLabel(m.size)}</small>
                </button>
              </div>
            ))}
          </div>
        </>
      )}
      {selected &&
        (excluded.has(selected.id) ? (
          <small>{t('该成员已排除', 'Excluded item')}</small>
        ) : (
          <Reader key={identity(file) + '/' + selected.id} file={file} member={selected} />
        ))}
    </>
  )
}

export function ReferenceInspector({ file }: { file: Attachment }) {
  const ref: ManagedReference = file.reference!
  const [items, setItems] = useState<Member[]>()
  const [error, fail] = useState('')
  const [retry, reload] = useState(0)
  const [confirm, ask] = useState(false)
  const draft = wb.chat.assets.includes(file)
  const valid = ref.project === wb.chatProject && ref.session === wb.chat.id && ref.state !== 'revoked'
  useEffect(() => {
    if (!valid) return
    let stale = false
    fail('')
    inspect<Contents>(ref, 'ref_list', { limit: 2048 }).then(
      (result) => {
        if (!stale) setItems(result.items)
      },
      (e) => {
        if (!stale) fail(String(e))
      },
    )
    return () => {
      stale = true
    }
  }, [ref.refId, retry, valid])
  if (!valid)
    return <p role="alert">{t('附件已撤销或会话已切换。', 'Revoked attachment or different chat.')}</p>
  return (
    <>
      <div>
        <strong className="select-text wrap-anywhere">{file.name}</strong>
        <p className="sub">
          {formatLabel(ref)} ·{' '}
          {t('托管副本，移除引用不会删除原件。', 'Managed copy. Removal leaves the original intact.')}
        </p>
        {ref.warning && <p className="wrap-anywhere">{ref.warning}</p>}
      </div>
      {error ? (
        <div role="alert">
          <p className="error">{error}</p>
          <B small click={() => reload(retry + 1)}>
            {t('重试', 'Retry')}
          </B>
        </div>
      ) : items ? (
        <Members file={file} items={items} />
      ) : (
        <small>{t('载入中…', 'Loading…')}</small>
      )}
      <div className="row flex-wrap gap-2">
        {draft && (
          <Drop
            label={t('重新定位', 'Locate')}
            items={[t('文件', 'File'), t('文件夹', 'Folder')]}
            choose={(i) => {
              run(relocate(file, true, i === 1))
              wb.dialog()
            }}
          />
        )}
        {!draft && (
          <B
            small
            disabled={!ready(ref)}
            click={() => {
              if (!wb.chat.assets.some((a) => identity(a) === identity(file)))
                wb.chat.assets.push(structuredClone(file))
              wb.update()
              wb.dialog()
            }}
          >
            {t('复制到草稿', 'Copy to draft')}
          </B>
        )}
        {!draft && (
          <B
            small
            danger
            disabled={wb.streaming}
            click={() => {
              if (!confirm) return ask(true)
              run(
                revoke(file).then(() => {
                  if (wb.attachment === file && wb.modal === 'ref') wb.dialog()
                }),
              )
            }}
          >
            {confirm ? t('确认撤销', 'Confirm revocation') : t('撤销引用', 'Revoke access')}
          </B>
        )}
        {confirm && (
          <small>
            {t(
              '所有共用该引用的消息都将无法再次读取。已提供给服务商的内容无法收回。',
              'All messages using this reference lose future access. Already shared content cannot be recalled.',
            )}
          </small>
        )}
        <B small primary disabled={ref.state === 'changing'} click={() => wb.dialog()}>
          {t('完成', 'Done')}
        </B>
      </div>
    </>
  )
}
