// Draws the output of claude/statusline above the prompt instead of under it,
// adds the permission mode to it, and clears the hints beside the mode's label.
// The label itself ("auto mode on") is Claude Code's own; no mod is handed it.
import { atom, read, update } from 'claude-code'
import type { Register } from 'claude-code'

// palette.toml names
const slate = '#A4B9CB'
const steel = '#6C7D8B'
const sky = '#E6F0F9'
const blue = '#6EBCFC'
const coral = '#F7939B'
const ink = '#05080B'

const MODES: Record<string, { label: string; color: string }> = {
  default: { label: 'manual', color: steel },
  acceptEdits: { label: 'edits', color: slate },
  plan: { label: 'plan', color: blue },
  auto: { label: 'auto', color: sky },
  dontAsk: { label: "don't ask", color: coral },
  bypassPermissions: { label: 'bypass', color: coral },
}

const NOTCH = '\ue0b2'

// Hints that go; anything else (ctrl+c again to exit, running shells) still shows
const HIDDEN_HINTS = [
  '(shift+tab to cycle)',
  'install gh for PR status',
  '← for agents',
  '? for shortcuts',
]

type Run = { text: string; color?: string; backgroundColor?: string; bold?: boolean }

const bar = atom({ plugin: 'powerline', key: 'bar' } as const, '')
const mode = { plugin: 'engine', key: 'mode' } as const

const hex = (rgb: string[]) =>
  '#' + rgb.map(n => Number(n).toString(16).padStart(2, '0')).join('').toUpperCase()

// The script writes one kind of run: ESC[<colours, bold>m text ESC[0m
const parse = (line: string): Run[] =>
  [...line.matchAll(/\x1b\[([\d;]+)m([^\x1b]*)\x1b\[0m/g)].map(([, style = '', text = '']) => {
    const color = style.match(/38;2;(\d+);(\d+);(\d+)/)
    const background = style.match(/48;2;(\d+);(\d+);(\d+)/)

    return {
      text,
      ...(color && { color: hex(color.slice(1)) }),
      ...(background && { backgroundColor: hex(background.slice(1)) }),
      ...(/;1$/.test(style) && { bold: true }),
    }
  })

const width = (runs: Run[]) => runs.reduce((sum, run) => sum + run.text.length, 0)

export const register: Register = on => {
  on('ui.render', { component: 'StatusLine' }, async ($, e) => {
    const text = e.props.text ?? ''

    // A drawing may not write state, so the write waits until it is done
    if (text !== '' && text !== (await read($, bar))) {
      $.clock.after(1, () => update($, bar, () => text))
    }

    const { Box } = $.ui.resolve(e)

    return <Box />
  })

  on('ui.render', { component: 'AbovePrompt' }, async ($, e, next) => {
    const runs = parse(await read($, bar))

    if (runs.length === 0 || e.props.hasSurvey) {
      return next(e)
    }

    const { value } = await $.state.get(mode)
    const { label, color } = MODES[value ?? 'default'] ?? { label: value ?? '', color: slate }

    // The gap between the two halves is the one run of spaces with no background
    const gap = runs.findIndex(run => !run.backgroundColor && run.text.trim() === '')
    const left = gap < 0 ? runs : runs.slice(0, gap)
    const [notch, ...context] = gap < 0 ? [] : runs.slice(gap + 1)
    const right: Run[] = [
      { text: NOTCH, color },
      { text: ` ${label} `, color: ink, backgroundColor: color },
      ...(notch ? [{ ...notch, backgroundColor: color }, ...context] : []),
    ]
    const isWide = width(left) + width(right) < e.props.bodyColumns

    const { Box, Text } = $.ui.resolve(e)
    const draw = (half: Run[]) => (
      <Text wrap="truncate">
        {half.map(({ text, ...style }) => (
          <Text {...style}>{text}</Text>
        ))}
      </Text>
    )

    return (
      <Box justifyContent="space-between" width={e.props.bodyColumns}>
        {draw(left)}
        {isWide ? draw(right) : null}
      </Box>
    )
  })

  on('ui.render', { component: 'PromptHint' }, ($, e, next) => {
    const hint = e.props.hint
      .split(' · ')
      .filter(part => !HIDDEN_HINTS.includes(part))
      .join(' · ')

    return next({ ...e, props: { ...e.props, hint } })
  })
}
