const PUNCTUATION_BREAKS = new Set([
  '，',
  '。',
  '！',
  '？',
  '；',
  '：',
  '、',
  ',',
  '.',
  '!',
  '?',
  ';',
  ':',
  '…',
  '\n',
])

function normalizeCaptionText(text: string) {
  return text.replace(/\s+/g, ' ').trim()
}

function charUnits(char: string) {
  if (/\s/.test(char)) {
    return 0.35
  }

  if (/[A-Za-z0-9]/.test(char)) {
    return 0.62
  }

  return 1
}

function measureUnits(text: string) {
  let units = 0

  for (const char of text) {
    units += charUnits(char)
  }

  return units
}

function splitIntoClauses(text: string) {
  const clauses: string[] = []
  let clause = ''

  for (const char of normalizeCaptionText(text)) {
    clause += char

    if (PUNCTUATION_BREAKS.has(char)) {
      const normalized = clause.trim()
      if (normalized) {
        clauses.push(normalized)
      }
      clause = ''
    }
  }

  const tail = clause.trim()
  if (tail) {
    clauses.push(tail)
  }

  return clauses
}

function wrapClause(clause: string, maxUnits: number) {
  const lines: string[] = []
  let current = ''

  for (const char of clause) {
    const next = current + char

    if (current && measureUnits(next) > maxUnits) {
      lines.push(current.trim())
      current = char
      continue
    }

    current = next
  }

  const normalized = current.trim()
  if (normalized) {
    lines.push(normalized)
  }

  return lines
}

export function estimateCaptionUnitsPerLine(availableWidth: number, fontSizeRem: number) {
  const fontSizePx = Math.max(fontSizeRem * 16, 12)
  const units = Math.floor(availableWidth / (fontSizePx * 0.92))

  return Math.max(8, units)
}

export function buildCaptionDisplay(
  text: string,
  {
    maxUnits,
    maxLines,
  }: {
    maxUnits: number
    maxLines: number
  },
) {
  if (!text.trim()) {
    return ''
  }

  const lines: string[] = []
  let currentLine = ''

  for (const clause of splitIntoClauses(text)) {
    const normalizedClause = clause.trim()
    if (!normalizedClause) {
      continue
    }

    if (!currentLine && measureUnits(normalizedClause) > maxUnits) {
      const wrapped = wrapClause(normalizedClause, maxUnits)
      currentLine = wrapped.pop() ?? ''
      lines.push(...wrapped)
      continue
    }

    const nextLine = `${currentLine}${normalizedClause}`
    if (!currentLine || measureUnits(nextLine) <= maxUnits) {
      currentLine = nextLine
      continue
    }

    lines.push(currentLine.trim())

    const wrapped = wrapClause(normalizedClause, maxUnits)
    currentLine = wrapped.pop() ?? ''
    lines.push(...wrapped)
  }

  const finalLine = currentLine.trim()
  if (finalLine) {
    lines.push(finalLine)
  }

  if (lines.length <= maxLines) {
    return lines.join('\n')
  }

  const tail = lines.slice(-maxLines)
  tail[0] = `…${tail[0]}`
  return tail.join('\n')
}
