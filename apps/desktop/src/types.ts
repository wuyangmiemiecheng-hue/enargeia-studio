export type View = 'scene' | 'camera'
export type Page = View | 'animation' | 'render'
export type MaterialReadback = {
  name: string
  kind: 'plain' | 'ramp' | 'linked' | 'complex'
  color: number[]
  roughness: number | null
  stops?: number[][]
  sources?: string[]
  grain?: boolean
}
export type Target = { id: string; name: string; material?: MaterialReadback | null }
export type Vector = number[]
export type Pose = { position: Vector; rotation: Vector; lens: number }
export type Sample = Pose & { frame: number }
export type Curve = { samples: Sample[]; keys: { position: number[]; rotation: number[]; lens: number[] } }
export type Gizmo = { x: Vector; y: Vector; z: Vector; center: Vector; size: number }
export type Scene = Sample & {
  start: number
  end: number
  fps: number
  width: number
  height: number
  version: number
  dirty: boolean
  camera: string
  cameraId?: string
  renderRisks?: string[]
  lensBusy?: boolean
  lensLock?: string
  cameras: string[]
  selected: Target | null
  shading: string
  instance: string
  objects: (Target & { type: string; position: Vector; dimensions: Vector })[]
  viewErrors?: Record<string, string>
  recovery?: string
  constraints: string[]
  fov: number
  projection: string
  sensorFit?: string
  sensor: number
  clipStart: number
  clipEnd: number
  shiftX: number
  shiftY: number
  dof: boolean
  aperture: number
  focusDistance: number
  gizmo: Gizmo | null
}
export type ManagedReference = {
  refId: string
  project: string
  session: string
  state: 'queued' | 'importing' | 'ready' | 'changing' | 'cancelled' | 'failed' | 'revoked'
  kind?: 'file' | 'folder' | 'archive'
  size?: number
  count?: number
  format?: string
  sensitive?: boolean
  warning?: string
  error?: string
  excluded: string[]
}
export type ReferenceRead = {
  file?: number
  refId: string
  member: string
  name: string
  status: 'provided' | 'partial' | 'unparsed' | 'error'
  detail?: string
}
export type Attachment = {
  reference?: ManagedReference
  path: string
  name: string
  hash?: string
  role: string
  frame?: number
  view?: View
  version?: number
  camera?: string
  cameraId?: string
  selected?: Target | null
  instance?: string
  box?: number[]
  pose?: Pose
  original?: string
  time?: number
  image?: boolean
  text?: string
  shading?: string
  colorManagement?: unknown
  previewSize?: number[]
  previewQuality?: unknown
  colorProfile?: unknown
}
export type Draft = { text: string; assets: Attachment[] }
export type Task = Draft & {
  // Stored snapshots are bounded. Full scene readback stays in RAM only during writes.
  objectCount?: number
  cameraCount?: number
  discussion?: boolean
  expandSelection?: boolean
  agent: Chat['agent']
  billingAccepted?: boolean
  accountKey?: string
  id: string
  session: string
  project: string
  scene: Scene | null
  motion?: Sample[]
  thread?: string
  model?: string
  effort?: string
}
export type Reply = {
  reads?: ReferenceRead[]
  referenceProgress?: { done: number; total: number }
  text: string
  thread?: string
  directory?: string
  events: string[]
  operations: Record<string, unknown>[]
  state: string
}
export type Stage = 'preparing' | 'responding' | 'approval' | 'applying' | 'readback' | 'verified' | 'written' | 'answered' | 'failed' | 'cancelled' | 'uncertain'
export type Message = {
  task: Task
  reply?: Reply
  before?: Attachment
  after?: Attachment
  result?: string
  stage?: Stage
  outcome?: string
}
export type Chat = Draft & {
  id: string
  name: string
  agent: 'codex' | 'claude'
  thread?: string
  directory?: string
  model?: string
  effort?: string
  history: Message[]
  archived?: boolean
}
export type Doc = {
  sessions: Chat[]
  active: string
  queue: Task[]
  page: Page
  layout: number
  swap?: boolean
  split: number
  width: number
  hide: boolean
  short: boolean
  loop: boolean
  guides: boolean
  poses: Attachment[]
  frame?: number
  presets: Record<string, RenderSettings>
}
export type Project = { id: string; name: string; path: string; doc: Doc; unclean?: boolean; missing?: boolean }
export type Prefs = {
  language: 'zh-CN' | 'en'
  permission: 'ask' | 'auto' | 'read'
  blender?: string
  theme?: 'system' | 'light' | 'dark'
  accent?: 'blue' | 'violet' | 'green' | 'amber' | 'rose'
  glass?: boolean
  intro?: boolean
  playbackMode?: 'smooth' | 'inspect'
  showFps?: boolean
  defaultLoop?: boolean
}
export type Setup = {
  testRun?: string
  blender: string
  blenders: string[]
  blenderMissing?: boolean
  ffmpeg: boolean
  projects: Project[]
  unlisted?: Project[]
  project: Project | null
  prefs: Prefs
  visible: boolean
  unclean?: boolean
}
export type Status = {
  installed: boolean
  loggedIn: boolean
  models: string[]
  mcp: boolean
  skills: string[]
  version: string
  claude: boolean
  error?: string
  efforts: Record<string, string[]>
  imageModels: string[]
  auth: string | null
  accountLabel?: string
  accountKey?: string
  mcpInstalled: boolean
  mcpVersion: string
  claudeLoggedIn: boolean
  claudeAuth?: string
  mcpError?: string
}
export type RenderSettings = {
  camera: string
  cameraId?: string
  sourceShot?: string
  acceptedRisks?: string[]
  testList?: string
  width: number
  height: number
  start: number
  end: number
  fps: number
  format: string
  engine: string
  samples: number
  denoise: boolean
  motionBlur: boolean
  device: string
  transparent: boolean
  name: string
  folder?: string
  frames?: number[]
}
export type Job = {
  integrity?: number
  elapsedMs?: number
  version: number
  id: string
  project: string
  name: string
  state: string
  completed: number
  total: number
  path: string
  error?: string
  settings: RenderSettings
  preview?: string
}
export type Dialog =
  | 'recoveries'
  | 'setup'
  | 'settings'
  | 'agent'
  | 'chats'
  | 'compare'
  | 'ref'
  | 'shade'
  | 'new'
  | 'approve'
  | 'exit'
  | 'queue'
  | 'poses'
  | 'recent'
  | 'objects'
  | 'camera'
  | 'send'
  | ''
export type Arguments = Record<string, unknown>
