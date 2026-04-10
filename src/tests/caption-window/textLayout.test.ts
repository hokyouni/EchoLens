import { describe, expect, test } from 'vitest'

import { buildCaptionDisplay, estimateCaptionUnitsPerLine } from '../../caption-window/textLayout'

describe('textLayout', () => {
  test('returns an empty string for blank captions', () => {
    expect(buildCaptionDisplay('   ', { maxUnits: 12, maxLines: 2 })).toBe('')
  })

  test('keeps only the most recent wrapped lines when a caption grows too long', () => {
    const display = buildCaptionDisplay('第一句，第二句，第三句，第四句。', {
      maxUnits: 4,
      maxLines: 2,
    })

    const lines = display.split('\n')

    expect(lines).toHaveLength(2)
    expect(lines[0]?.startsWith('…')).toBe(true)
    expect(lines[1]).toContain('第四句')
  })

  test('wraps long clauses even without punctuation', () => {
    const display = buildCaptionDisplay('helloworldagain', {
      maxUnits: 4,
      maxLines: 3,
    })

    expect(display.split('\n')).toHaveLength(3)
  })

  test('estimates a sensible minimum number of units per line', () => {
    expect(estimateCaptionUnitsPerLine(40, 4)).toBe(8)
    expect(estimateCaptionUnitsPerLine(640, 2)).toBeGreaterThan(8)
  })
})
