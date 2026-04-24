const LAYOUT_STORAGE_KEY = 'echolens-dashboard-layout'
const SPANS_STORAGE_KEY = 'echolens-dashboard-spans'
const DASHBOARD_LAYOUT_EVENT = 'echolens-dashboard-layout-change'
const DASHBOARD_SPANS_EVENT = 'echolens-dashboard-spans-change'

export const DASHBOARD_WIDGET_IDS = [
  'engine_status',
  'session_health',
  'recent_caption',
  'overlay_status',
  'translation_status',
  'audio',
  'source_language',
  'target_language',
  'api_key',
] as const

export type DashboardWidgetId = typeof DASHBOARD_WIDGET_IDS[number]
export type DashboardWidgetSpan = 3 | 6 | 12

export const DASHBOARD_WIDGET_SIZE_OPTIONS: DashboardWidgetSpan[] = [3, 6, 12]

const DEFAULT_WIDGET_SPANS: Record<DashboardWidgetId, DashboardWidgetSpan> = {
  engine_status: 6,
  session_health: 6,
  recent_caption: 6,
  overlay_status: 3,
  translation_status: 3,
  audio: 3,
  source_language: 3,
  target_language: 3,
  api_key: 3,
}

function normalizeLayout(ids: string[] | null | undefined): DashboardWidgetId[] {
  const seen = new Set<DashboardWidgetId>()
  const normalized: DashboardWidgetId[] = []

  for (const id of ids ?? []) {
    if (!DASHBOARD_WIDGET_IDS.includes(id as DashboardWidgetId)) {
      continue
    }

    const widgetId = id as DashboardWidgetId
    if (seen.has(widgetId)) {
      continue
    }

    seen.add(widgetId)
    normalized.push(widgetId)
  }

  return normalized
}

function normalizeSpans(
  spans: Partial<Record<DashboardWidgetId, number>> | null | undefined,
): Record<DashboardWidgetId, DashboardWidgetSpan> {
  const normalized = { ...DEFAULT_WIDGET_SPANS }

  for (const widgetId of DASHBOARD_WIDGET_IDS) {
    const candidate = spans?.[widgetId]
    if (candidate === 3 || candidate === 6 || candidate === 12) {
      normalized[widgetId] = candidate
    }
  }

  return normalized
}

function loadLayout(): DashboardWidgetId[] {
  if (typeof window === 'undefined') {
    return [...DASHBOARD_WIDGET_IDS]
  }

  try {
    const raw = window.localStorage.getItem(LAYOUT_STORAGE_KEY)
    if (!raw) {
      return [...DASHBOARD_WIDGET_IDS]
    }

    const parsed = JSON.parse(raw)
    if (Array.isArray(parsed)) {
      const normalized = normalizeLayout(parsed)
      return normalized.length > 0 ? normalized : [...DASHBOARD_WIDGET_IDS]
    }
  } catch {
    // ignore corrupt storage
  }

  return [...DASHBOARD_WIDGET_IDS]
}

function loadSpans(): Record<DashboardWidgetId, DashboardWidgetSpan> {
  if (typeof window === 'undefined') {
    return { ...DEFAULT_WIDGET_SPANS }
  }

  try {
    const raw = window.localStorage.getItem(SPANS_STORAGE_KEY)
    if (!raw) {
      return { ...DEFAULT_WIDGET_SPANS }
    }

    const parsed = JSON.parse(raw)
    if (parsed && typeof parsed === 'object') {
      return normalizeSpans(parsed as Partial<Record<DashboardWidgetId, number>>)
    }
  } catch {
    // ignore corrupt storage
  }

  return { ...DEFAULT_WIDGET_SPANS }
}

function emitLayoutChange(layout: DashboardWidgetId[]) {
  if (typeof window === 'undefined') {
    return
  }

  window.dispatchEvent(new CustomEvent<DashboardWidgetId[]>(DASHBOARD_LAYOUT_EVENT, { detail: layout }))
}

function emitSpansChange(spans: Record<DashboardWidgetId, DashboardWidgetSpan>) {
  if (typeof window === 'undefined') {
    return
  }

  window.dispatchEvent(new CustomEvent<Record<DashboardWidgetId, DashboardWidgetSpan>>(DASHBOARD_SPANS_EVENT, { detail: spans }))
}

export function getDashboardLayout(): DashboardWidgetId[] {
  return loadLayout()
}

export function getDashboardWidgetSpans(): Record<DashboardWidgetId, DashboardWidgetSpan> {
  return loadSpans()
}

export function setDashboardLayout(layout: DashboardWidgetId[]): void {
  const normalizedLayout = normalizeLayout(layout)

  if (typeof window !== 'undefined') {
    try {
      window.localStorage.setItem(LAYOUT_STORAGE_KEY, JSON.stringify(normalizedLayout))
    } catch {
      // ignore storage failures
    }
  }

  emitLayoutChange(normalizedLayout)
}

export function setDashboardWidgetSpan(widgetId: DashboardWidgetId, span: DashboardWidgetSpan): void {
  const nextSpans = {
    ...loadSpans(),
    [widgetId]: span,
  }

  if (typeof window !== 'undefined') {
    try {
      window.localStorage.setItem(SPANS_STORAGE_KEY, JSON.stringify(nextSpans))
    } catch {
      // ignore storage failures
    }
  }

  emitSpansChange(nextSpans)
}

export function resetDashboardLayout(): void {
  setDashboardLayout([...DASHBOARD_WIDGET_IDS])
}

export function resetDashboardWidgetSpans(): void {
  const nextSpans = { ...DEFAULT_WIDGET_SPANS }

  if (typeof window !== 'undefined') {
    try {
      window.localStorage.setItem(SPANS_STORAGE_KEY, JSON.stringify(nextSpans))
    } catch {
      // ignore storage failures
    }
  }

  emitSpansChange(nextSpans)
}

export function onDashboardLayoutChange(listener: (layout: DashboardWidgetId[]) => void): () => void {
  if (typeof window === 'undefined') {
    return () => {}
  }

  const handleChange = (event: Event) => {
    listener((event as CustomEvent<DashboardWidgetId[]>).detail)
  }

  window.addEventListener(DASHBOARD_LAYOUT_EVENT, handleChange)

  return () => {
    window.removeEventListener(DASHBOARD_LAYOUT_EVENT, handleChange)
  }
}

export function onDashboardSpansChange(
  listener: (spans: Record<DashboardWidgetId, DashboardWidgetSpan>) => void,
): () => void {
  if (typeof window === 'undefined') {
    return () => {}
  }

  const handleChange = (event: Event) => {
    listener((event as CustomEvent<Record<DashboardWidgetId, DashboardWidgetSpan>>).detail)
  }

  window.addEventListener(DASHBOARD_SPANS_EVENT, handleChange)

  return () => {
    window.removeEventListener(DASHBOARD_SPANS_EVENT, handleChange)
  }
}
