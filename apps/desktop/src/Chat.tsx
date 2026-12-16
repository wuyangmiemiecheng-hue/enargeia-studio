import { useEffect, useRef, useState } from 'react'
import { GlassButtonGroup as Group, GlassButtonGroupItem as Item } from '@/components/liquid-glass'
import {
  GlassPopover as Pop,
  GlassPopoverTrigger as Trigger,
  GlassPopoverContent as Content,
  GlassPopoverTitle as PopTitle,
  GlassPopoverClose as Done,
} from '@/components/liquid-glass/glass-popover'
import { B, IB, I, slate, Drop } from './ui'
import { t, wb, run, newChat } from './core'
import { capture, files, paste, Thumb, label, preview } from './assets'
import { confirmation, pending, submit, request, resume, stop, isPaused, isStopping, sameFrame,
  canExpand, toggleExpansion, toggleDiscussion, selectionIds } from './agent'
import type { Attachment, Chat as Session, Draft, Stage } from './types'
function phase(stage: Stage) {
  const phases: Record<Stage, string> = {
    preparing: t('准备中', 'Preparing'),
    responding: t('回复中', 'Replying'),
    approval: t('已生成方案，待确认', 'Awaiting approval'),
    applying: t('正在写入', 'Applying'),
    readback: t('正在核对结果', 'Checking changes'),
    verified: t('已核验', 'Verified'),
    written: t('已写入', 'Applied'),
    answered: t('已回复', 'Replied'),
    failed: t('失败', 'Failed'),
    cancelled: t('已取消', 'Cancelled'),
    uncertain: t('待核对', 'Needs review'),
  }
  return phases[stage]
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
function Chip({ file, i, edit = false }: { file: Attachment; i: number; edit?: boolean }) {
  const list = wb.chat.assets
  const duplicate = !file.frame && file.hash && list.some(other => other.name === file.name && file.hash !== other.hash)
  const display = label(file) + (duplicate ? ' · ' + file.hash!.slice(0, 8) : '')
  return (
    <div className="attachment">
      <div
        role="link"
        className="row gap-2 min-w-0 cursor-pointer"
        tabIndex={0}
        onKeyDown={(e) => {
          if (e.key === 'Enter') preview(file)
        }}
        onClick={() => preview(file)}
      >
        <Thumb file={file} />
        <span className="truncate" title={display}>
          {display}
        </span>
      </div>
      {edit ? (
        <>
          <Drop
            label={roleNames()[roles.indexOf(file.role)] || file.role}
            items={[...roleNames(), t('上移', 'Move up'), t('下移', 'Move down')]}
            choose={(index) => {
              if (index < roles.length) file.role = roles[index]
              else {
                const j = i + (index === roles.length ? -1 : 1)
                if (list[j]) [list[i], list[j]] = [list[j], list[i]]
              }
              wb.update()
            }}
          />
          <IB
            small
            n="cross"
            label={t('移除引用', 'Remove attachment')}
            onClick={() => {
              list.splice(i, 1)
              wb.update()
            }}
          />
        </>
      ) : (
        <small>{roleNames()[roles.indexOf(file.role)]}</small>
      )}
    </div>
  )
}
export function sendKey(e: Pick<KeyboardEvent, 'key' | 'shiftKey' | 'isComposing' | 'keyCode'>) {
  return e.key === 'Enter' && !e.shiftKey && !e.isComposing && e.keyCode !== 229
}
function insert(draft: Draft, session = wb.chat) {
  if (session.text || session.assets.length) {
    wb.note(t('请先处理现有草稿', 'Keep or send your current draft first'))
    return false
  }
  session.text = draft.text
  session.assets = structuredClone(draft.assets)
  wb.update({ active: session.id, hide: false })
  wb.dialog()
  return true
}
// Only collapse verified JSON payloads. Later refresh or comparison errors stay visible.
export function Receipt({ text }: { text: string }) {
  const lines = text.split('\n')
  if (/^(写入回执|Write receipt) · v\d+$/.test(lines[0])) {
    const last = lines.findIndex((line, i) => i > 0 && /^(?:\]|\}|\[\]|\{\})$/.test(line))
    if (last > 0) {
      const body = lines.slice(1, last + 1).join('\n')
      try {
        JSON.parse(body)
        return (
          <>
            <details>
              <summary>
                {lines[0]} · {t('技术详情', 'Details')}
              </summary>
              <pre>{body}</pre>
            </details>
            {last + 1 < lines.length && (
              <pre role="alert" className="error">
                {lines.slice(last + 1).join('\n')}
              </pre>
            )}
          </>
        )
      } catch {
        /* Preserve unrecognized output verbatim. */
      }
    }
  }
  return <pre className="tip">{text}</pre>
}
export function Chat() {
  const c = wb.chat,
    a = wb.agent,
    q = wb.doc.queue
  const scroll = useRef<HTMLDivElement>(null),
    input = useRef<HTMLTextAreaElement>(null)
  const send = () => {
    try {
      request()
    } catch (e) {
      wb.note(e)
    }
  }
  useEffect(() => {
    const refresh = () => {
      if (!document.hidden) run(wb.refreshIdentity())
    }
    window.addEventListener('focus', refresh)
    const timer = window.setInterval(refresh, 30000)
    return () => {
      window.removeEventListener('focus', refresh)
      window.clearInterval(timer)
    }
  }, [])
  useEffect(() => {
    const n = scroll.current
    if (n) n.scrollTop = n.scrollHeight
  }, [c.id, c.history.length, c.history.at(-1)?.reply?.text, c.history.at(-1)?.stage])
  return (
    <>
      <div className="bar">
        <strong className="row gap-2.5 min-w-0">
          <I n="chat" />
          <span className="truncate">{c.name}</span>
        </strong>
        <Group size="sm" material="tinted" className={slate} aria-label={t('对话工具', 'Chat tools')}>
          <Item
            aria-label={t('会话历史', 'Chat history')}
            title={t('会话历史', 'Chat history')}
            onClick={() => wb.dialog('chats')}
          >
            <I n="chat" />
          </Item>
          <Item
            aria-label={t('收起聊天', 'Hide chat')}
            title={t('收起聊天', 'Hide chat')}
            onClick={() => wb.update({ hide: true })}
          >
            <I n="collapse" />
          </Item>
        </Group>
      </div>
      <div className="chatlog" ref={scroll}>
        {!c.history.length && (
          <div className="chat-empty">
            <p>
              {t(
                '拖入空间照片，告诉我你想还原什么',
                'Drop a photo and describe the space you want to recreate.',
              )}
            </p>
          </div>
        )}
        {c.history.map(({ task, reply, result, before, after, stage, outcome }) => (
          <section key={task.id} data-stage={stage}>
            {task.assets.map((a, i) => (
              <Chip key={i} i={i} file={a} />
            ))}
            {task.text && <div className="bubble">{task.text}</div>}
            {task.scene?.selected && !task.assets.some(a => a.selected) && (
              <small className="wrap-anywhere">
                {task.discussion ? t('问答', 'Discussion') : task.expandSelection ? t('已扩展范围', 'Expanded scope') : t('已锁定', 'Locked')}
                {' · '}{task.scene.selected.name}
              </small>
            )}
            <div className="sender">
              {task.agent === 'claude' ? 'Claude Code' : 'Codex'}{' '}
              <small>
                {stage
                  ? phase(stage)
                  : reply?.state === 'done'
                    ? reply.operations?.length
                      ? t('已生成方案', 'Proposal ready')
                      : t('已回复', 'Replied')
                    : reply?.state || t('待核对', 'Review')}
              </small>
            </div>
            {outcome && (
              <p className="whitespace-pre-wrap wrap-anywhere" role="status">
                {outcome}
              </p>
            )}
            {reply?.text && (outcome || reply.state === 'error') ? (
              <details>
                <summary>
                  {reply.state === 'error' ? t('错误详情', 'Error details') : t('原始回复', 'Original reply')}
                </summary>
                <p className="whitespace-pre-wrap wrap-anywhere">{reply.text}</p>
              </details>
            ) : (
              <p className="whitespace-pre-wrap wrap-anywhere">{reply?.text}</p>
            )}
            {!!reply?.events?.length && (
              <details>
                <summary>{t('工具日志', 'Tool log')}</summary>
                <pre>{reply.events.join('\n')}</pre>
              </details>
            )}
            {reply?.operations?.length ? (
              <details>
                <summary>{t('操作提案', 'Proposed operations')}</summary>
                <pre>{JSON.stringify(reply.operations, null, 2)}</pre>
              </details>
            ) : null}
            {result && <Receipt text={result} />}
            <div className="row flex-wrap gap-2 mt-3 mb-4">
              {before &&
                after &&
                task.project === wb.chatProject &&
                task.session === c.id &&
                sameFrame(before, after, task) && (
                  <B
                    small
                    click={() => {
                      wb.comparison = [before, after]
                      wb.dialog('compare')
                    }}
                  >
                    {t('同帧对比', 'Compare frame')}
                  </B>
                )}
              <B small click={() => insert(task)}>
                {t('复制到草稿', 'Copy to draft')}
              </B>
            </div>
          </section>
        ))}
      </div>
      {(wb.streaming || q.length > 0) && (
        <div className="task">
          <B small click={() => wb.dialog('queue')}>
            {wb.streaming ? t('任务中', 'Working') : t('已暂停', 'Paused')} · {q.length}
          </B>
          {wb.streaming ? (
            <B small danger disabled={isStopping()} click={() => run(stop())}>
              {isStopping() ? t('停止中…', 'Stopping…') : t('停止', 'Stop')}
            </B>
          ) : (
            <B small click={resume}>
              {t('继续', 'Resume')}
            </B>
          )}
        </div>
      )}
      <div className="composer">
        <div className="draft-assets">
          {c.assets.map((a, i) => (
            <Chip key={a.path + i} i={i} file={a} edit />
          ))}
        </div>
        <textarea
          ref={input}
          aria-label={t('修改意见', 'Message')}
          placeholder={
            wb.scene && !wb.error
              ? t('描述修改，或从视口引用画面…', 'Describe a change or attach a view…')
              : t('直接提问，当前不操作 Blender…', 'Ask a question without editing Blender…')
          }
          disabled={!wb.chatProject}
          value={c.text}
          onChange={(e) => {
            c.text = e.target.value
            wb.update()
          }}
          onKeyDown={(e) => {
            if (sendKey(e.nativeEvent)) {
              e.preventDefault()
              send()
            }
          }}
          onPaste={(e) => {
            const f = Array.from(e.clipboardData.files)
            if (f.length) {
              e.preventDefault()
              run(paste(f))
            }
          }}
        />
        <div className="row gap-2">
          <IB
            n="plus"
            label={t('添加素材', 'Add files')}
            disabled={!wb.project}
            onClick={() => run(files())}
          />
          <Pop>
            <Trigger>
              {c.agent === 'claude' ? 'Claude' : 'Codex'}
              <I n="down" />
            </Trigger>
            <Content side="top" align="start" over="edge">
              <PopTitle>{c.agent === 'claude' ? 'Claude Code' : t('本机 Codex', 'Local Codex')}</PopTitle>
              <p className="text-sm leading-6 my-3 wrap-anywhere">
                {(c.agent === 'claude' ? a?.claudeLoggedIn : a?.loggedIn)
                  ? t('已登录', 'Signed in') +
                    (c.agent === 'codex' && a?.accountLabel ? ' · ' + a.accountLabel : '')
                  : t('请检查登录与模型权限', 'Check sign-in and model access')}
              </p>
              <Done
                onClick={() => {
                  wb.dialog('agent')
                  if (!a) run(wb.checkAgent())
                }}
              >
                {t('模型与权限', 'Model & access')}
              </Done>
            </Content>
          </Pop>
          <span className="flex-1" />
          <IB
            n="frame"
            disabled={!wb.scene}
            label={t('引用画面', 'Attach view')}
            onClick={() => run(capture())}
          />
          <IB
            n="up"
            active
            disabled={!wb.chatProject}
            label={wb.streaming ? t('加入队列', 'Queue') : t('发送', 'Send')}
            onClick={send}
          />
        </div>
      </div>
    </>
  )
}
export function ChatDialog() {
  const [input, set] = useState('')
  const d = wb.doc,
    a = wb.agent,
    c = wb.chat
  function add(agent: Session['agent'] = 'codex') {
    const chat = newChat(
      input.trim() || (agent === 'codex' ? 'Codex ' : 'Claude ') + (d.sessions.length + 1),
      agent,
    )
    d.sessions.push(chat)
    wb.update({ active: chat.id })
    wb.dialog()
  }
  switch (wb.modal) {
    case 'chats':
      return (
        <>
          {d.sessions.map((s) => (
            <div key={s.id} className="row gap-2">
              <div className="flex-1 truncate" title={s.name}>
                {s.name} · {s.history.length}
              </div>
              <B
                small
                click={() => {
                  s.archived = false
                  wb.update({ active: s.id })
                  wb.dialog()
                }}
              >
                {s.archived ? t('恢复', 'Restore') : t('切换', 'Switch')}
              </B>
              <B
                small
                disabled={!input.trim()}
                click={() => {
                  s.name = input.trim()
                  wb.update()
                }}
              >
                {t('重命名', 'Rename')}
              </B>
              <B
                small
                disabled={c === s || s.archived || wb.streaming || d.queue.some((k) => k.session === s.id)}
                click={() => {
                  s.archived = true
                  wb.update()
                }}
              >
                {t('归档', 'Archive')}
              </B>
            </div>
          ))}
          <input
            value={input}
            onChange={(e) => set(e.target.value)}
            placeholder={t('会话名称', 'Session name')}
          />
          <B primary click={() => add('codex')}>
            {t('新建 Codex 会话', 'New Codex session')}
          </B>
          <B disabled={!a?.claudeLoggedIn} click={() => add('claude')}>
            {t('新建 Claude Code 会话', 'New Claude Code session')}
          </B>
          <B small disabled={wb.checking} click={() => run(wb.checkAgent())}>
            {t('检测其他客户端', 'Check other clients')}
          </B>
          {c.thread && (
            <small>
              {t(
                '若无法续聊，可新建会话。旧历史留在本机。',
                'If resume fails, create a new chat. History stays local.',
              )}
            </small>
          )}
          {c.agent === 'codex' && c.directory && (
            <details className="tip">
              <summary>{t('Codex 项目目录', 'Codex project directory')}</summary>
              <p>
                {t(
                  '显境已关联，官方侧栏未验证。可在 Codex 中打开下方目录，旧会话继续使用原目录。',
                  'Linked in Enargeia. Codex sidebar unverified. Open the folder in Codex. Older chats retain the original directory.',
                )}
              </p>
              <p className="select-text wrap-anywhere">{c.directory}</p>
              {c.thread && <p className="select-text wrap-anywhere">{t('当前线程', 'Active thread')} · {c.thread}</p>}
            </details>
          )}
        </>
      )
    case 'agent': {
      const models = a?.models || [],
        efforts = a?.efforts?.[c.model || ''] || []
      return (
        <>
          <div className="tip">
            Codex · {a?.version} · {a?.accountLabel || a?.auth || t('未确认登录', 'Authentication unknown')}
            <br />
            MCP {a?.mcpVersion} · {a?.mcp ? t('已连接', 'Connected') : t('未验证', 'Not verified')}
            <br />
            {a?.error}
          </div>
          {c.agent === 'codex' && models.length > 0 && (
            <Drop
              label={c.model || t('默认模型', 'Default model')}
              items={[t('默认模型', 'Default model'), ...models]}
              choose={(i) => {
                c.model = models[i - 1]
                c.effort = undefined
                wb.update()
              }}
            />
          )}
          {efforts.length > 0 && (
            <Drop
              label={c.effort || t('推理深度', 'Reasoning')}
              items={efforts}
              choose={(i) => {
                c.effort = efforts[i]
                wb.update()
              }}
            />
          )}
          <details>
            <summary>Skills</summary>
            <pre>{a?.skills.join('\n')}</pre>
          </details>
          <small>
            Claude Code ·{' '}
            {a?.claudeLoggedIn
              ? t('已登录', 'Signed in')
              : a?.claude
                ? t('未登录', 'Signed out')
                : t('未检测到', 'Not detected')}
            <br />
            Neeno · {t('接口未核实', 'Interface unverified')}
          </small>
          <B click={() => wb.dialog('chats')}>{t('切换 Agent 或新建会话', 'Choose agent or create chat')}</B>
          <B click={() => wb.dialog('settings')}>{t('工程权限', 'Project permissions')}</B>
          <B primary disabled={wb.checking} click={() => run(wb.checkAgent())}>
            {wb.checking ? t('检测中…', 'Checking…') : t('重新检测', 'Check again')}
          </B>
        </>
      )
    }
    case 'queue':
      return (
        <>
          {d.queue.map((q, i) => (
            <div className="row gap-2" key={q.id}>
              <span className="flex-1 truncate">
                {i + 1} · {d.sessions.find(s => s.id === q.session)?.name} · {q.text || q.assets[0]?.name}
              </span>
              <B
                small
                click={() => {
                  const s = d.sessions.find((s) => s.id === q.session)
                  if (s && insert(q, s)) {
                    d.queue.splice(i, 1)
                    wb.update()
                  }
                }}
              >
                {t('编辑', 'Edit')}
              </B>
              <IB
                small
                n="cross"
                label={t('移除', 'Remove')}
                onClick={() => {
                  d.queue.splice(i, 1)
                  wb.update()
                }}
              />
            </div>
          ))}
          {d.queue.length === 0 && t('没有等待任务', 'No waiting tasks')}
        </>
      )
    case 'send': {
      if (!pending) return null
      const { data, bytes, overLimit } = confirmation(pending)
      const ids = selectionIds(pending)
      const targets = pending.scene?.objects.filter(o => ids.includes(o.id)) || []
      return (
        <>
          <div className="tip">
            {pending.agent === 'codex' && !pending.scene
              ? t(
                  '通过本机 Codex 发送本条消息和所列附件，使用已登录 ChatGPT 账号的额度。',
                  'Send this message and listed attachments via local Codex using your signed-in ChatGPT quota.',
                )
              : pending.agent === 'claude'
                ? t(
                    '发送消息、附件和场景数据至 Claude Code。将按原客户端当前账户及计费渠道执行，可能产生额外费用。确认发送即表示同意该费用。',
                    'Use Claude Code to send this message, attachments and scene data. You agree to potential charges through the billing channel of your signed-in Claude Code client.',
                  )
                : t(
                    '通过本机 Codex 发送本条消息、附件和场景数据至已登录的 ChatGPT，使用该账号额度。工程写入需要另行批准。',
                    'Send this message, attachments and scene data via local Codex to the signed-in ChatGPT account. Uses account quota. Changes require separate approval.',
                  )}
          </div>
          {pending.agent === 'codex' && (
            <small className="wrap-anywhere">
              {wb.agent?.accountLabel || t('请核对当前 ChatGPT 登录', 'Check your current ChatGPT sign-in')}
              {!c.thread &&
                t(
                  ' · 首次发送会在 Codex 中关联项目名称、独立对话目录和本次会话。',
                  ' · On first send, Codex associates the project name, dedicated chat directory and conversation.',
                )}
            </small>
          )}
          {!pending.scene && (
            <p>{t('当前只聊天，不发送场景或执行修改。', 'Chat only. No scene data or edits.')}</p>
          )}
          <p className="wrap-anywhere">{pending.text}</p>
          {pending.scene && (
            <>
              {!!ids.length && (
                <div className="tip wrap-anywhere" data-send-scope={pending.discussion ? 'read' : pending.expandSelection ? 'expanded' : 'locked'}>
                  <b>{pending.discussion
                    ? t('仅用于回答', 'For context only')
                    : pending.expandSelection
                      ? t('可提议多对象修改，写入前须再次核对范围', 'Multiple objects allowed. Review all targets before applying.')
                      : t('写入限于以下目标', 'Changes limited to')}</b>
                  {targets.map(target => (
                    <p key={target.id} className="select-text">{target.name} · {target.id}</p>
                  ))}
                </div>
              )}
              <div className="row flex-wrap gap-2">
                {pending.agent === 'codex' && (
                  <B small click={toggleDiscussion}>
                    {pending.discussion
                      ? t('仅问答 · 切换为可提案', 'Read only · Enable proposals')
                      : t('切换为仅问答', 'Switch to discussion')}
                  </B>
                )}
                {!pending.discussion && canExpand(pending) && (
                  <B small click={toggleExpansion}>
                    {pending.expandSelection
                      ? t('恢复单对象限制', 'Limit to selection')
                      : t('允许提议其他目标', 'Allow other targets')}
                  </B>
                )}
              </div>
            </>
          )}
          {pending.assets.map((v, i) => (
            <small key={i}>
              {label(v)} · {v.role} · {v.image ? t('图片', 'Image') : t('文本', 'Text')}
              {v.hash && ' · ' + v.hash.slice(0, 8)}
            </small>
          ))}
          <details>
            <summary>
              {pending.scene
                ? t('场景摘要', 'Scene summary') + ' · ' + pending.scene.objects.length + '/' + (pending.objectCount ?? pending.scene.objects.length)
                : t('附件数据', 'Attachment data')}
              {' · '}{Math.ceil(bytes / 1024)} KiB {t('文本与数据', 'text and data')}
            </summary>
            <pre>{JSON.stringify(data, null, 2)}</pre>
          </details>
          {overLimit && <p role="alert">{t('超过 2 MiB，请分批发送。', 'Over 2 MiB. Split this message.')}</p>}
          <B
            disabled={wb.checking || overLimit}
            primary
            click={() => {
              try {
                submit()
              } catch (e) {
                wb.note(e)
              }
            }}
          >
            {wb.checking
              ? t('检测中…', 'Checking…')
              : wb.streaming
                ? t('确认排队', 'Queue')
                : t('确认发送', 'Confirm send')}
          </B>
        </>
      )
    }
  }
}
