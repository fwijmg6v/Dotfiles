// Wraps the text of Claude's replies at COLUMNS however wide the window is. Tables
// and code blocks keep the whole window: Claude Code sizes tables to it, and
// folded code is hard to read. Only the drawing changes: the stored text and
// /copy keep their own line breaks.
import type { Register } from 'claude-code'

const COLUMNS = 100
const BULLET = '● ' // opens a reply; its later blocks are indented as far

type Part = { text: string; isWide: boolean }

const FENCE = /^(`{3,}|~{3,})/
const TABLE_RULE = /^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)+\|?\s*$/

// Splits markdown into text and wide parts. Fences indented under a list item
// stay with the text, or the list would fall apart.
const split = (markdown: string): Part[] => {
  const parts: { lines: string[]; isWide: boolean }[] = []
  const lines = markdown.split('\n')
  let fence = ''
  let isTable = false

  lines.forEach((line, i) => {
    const mark = line.match(FENCE)?.[1] ?? ''
    const isFenceLine = fence !== '' || mark !== ''
    const opens = fence === '' && mark !== ''
    const startsTable =
      !isFenceLine && !isTable && line.includes('|') && TABLE_RULE.test(lines[i + 1] ?? '')

    if (opens) {
      fence = mark
    } else if (fence !== '' && mark.startsWith(fence) && line.trim() === mark) {
      fence = ''
    }

    isTable = !isFenceLine && (startsTable || (isTable && line.includes('|')))

    const isWide = isFenceLine || isTable
    const last = parts.at(-1)

    if (last && last.isWide === isWide && !opens && !startsTable) {
      last.lines.push(line)
    } else {
      parts.push({ lines: [line], isWide })
    }
  })

  return parts
    .map(part => ({ text: part.lines.join('\n').replace(/^\n+|\s+$/g, ''), isWide: part.isWide }))
    .filter(part => part.text !== '')
}

export const register: Register = on => {
  on('ui.render', { component: 'AssistantMessage' }, ($, e, next) => {
    const columns = e.viewport?.columns ?? 0

    // A narrow window wraps by itself, and a summary has a mark only Claude Code draws
    if (columns <= COLUMNS || e.props.isSummary) {
      return next(e)
    }

    const { Box, Markdown, Text } = $.ui.resolve(e)
    const indent = BULLET.length

    return (
      <Box>
        <Text>{e.props.isFirstOfReply ? BULLET : ' '.repeat(indent)}</Text>
        <Box flexDirection="column" gap={1}>
          {split(e.props.text).map(({ text, isWide }) => (
            <Box width={(isWide ? columns : COLUMNS) - indent}>
              <Markdown text={text} />
            </Box>
          ))}
        </Box>
      </Box>
    )
  })
}
