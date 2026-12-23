// Draws the output of claude/statusline above the prompt instead of under it,
// adds the permission mode to it, and clears the hints beside the mode's label.
// While a turn runs it shows the time and tokens too, in place of the spinner.
// The label itself ("auto mode on") is Claude Code's own; no mod is handed it.
import { atom, read, update } from 'claude-code'
import type { Register } from 'claude-code'

import type { Progress } from '../types'

// palette.toml names
const slate = '#A4B9CB'
const steel = '#6C7D8B'
const iron = '#424F5A'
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

const TICK_MS = 1000
const CHARS_PER_TOKEN = 4 // a guess until a request ends and the API says

const bar = atom({ plugin: 'powerline', key: 'bar' } as const, '')
const progress = atom({ plugin: 'powerline', key: 'progress' } as const, null)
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

const clock = (seconds: number) =>
  seconds < 60 ? `${seconds}s` : `${Math.floor(seconds / 60)}m ${seconds % 60}s`

const count = (tokens: number) => (tokens < 1000 ? `${tokens}` : `${(tokens / 1000).toFixed(1)}k`)

export const register: Register = on => {
  // The running turn of the main conversation; agents' turns are left out
  let turnId = ''
  let tokens = 0
  let streamedChars = 0
  let stopTicking = () => {}

  on('turn.start', async ($, e, next) => {
    if (e.agentId === undefined) {
      const startedAt = await $.clock.now()
      const tick = async () => {
        const seconds = Math.round(((await $.clock.now()) - startedAt) / 1000)
        const now: Progress = { seconds, tokens: tokens + Math.round(streamedChars / CHARS_PER_TOKEN) }

        // The turn may have ended while this waited for the time
        if (turnId === e.turnId) {
          await update($, progress, () => now)
        }
      }

      stopTicking()
      turnId = e.turnId
      tokens = 0
      streamedChars = 0
      const timer = $.clock.every(TICK_MS, tick)
      stopTicking = () => timer.cancel()
      await tick()
    }

    return next(e)
  })

  on('turn.step', async function* ($, e, next) {
    if (e.agentId !== undefined) {
      return yield* next(e)
    }

    const response = next(e)
    let piece = await response.next()

    while (!piece.done) {
      if ('text' in piece.value) {
        streamedChars += piece.value.text.length
      } else if ('json' in piece.value) {
        streamedChars += piece.value.json.length
      }

      yield piece.value
      piece = await response.next()
    }

    tokens += piece.value.usage?.output_tokens ?? Math.round(streamedChars / CHARS_PER_TOKEN)
    streamedChars = 0

    return piece.value
  })

  on('turn.complete', async ($, e, next) => {
    if (e.turnId === turnId) {
      stopTicking()
      turnId = ''
      await update($, progress, () => null)
    }

    return next(e)
  })

  // No animation; a message (compacting, retrying) still shows
  on('ui.render', { component: 'Spinner' }, ($, e) => {
    const { Box, Text } = $.ui.resolve(e)
    const { message, suffix } = e.props

    return message === null ? <Box /> : <Text dimColor>{message + suffix}</Text>
  })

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
    const running = await read($, progress)
    const right: Run[] = [
      ...(running
        ? [
            { text: NOTCH, color: iron },
            {
              text: ` ${clock(running.seconds)} · ${count(running.tokens)} tokens `,
              color: sky,
              backgroundColor: iron,
            },
          ]
        : []),
      { text: NOTCH, color, ...(running && { backgroundColor: iron }) },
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

    // Too narrow for one row: the right half goes under the left one
    return (
      <Box
        flexDirection={isWide ? 'row' : 'column'}
        justifyContent="space-between"
        width={e.props.bodyColumns}
      >
        {draw(left)}
        {isWide ? draw(right) : <Box justifyContent="flex-end">{draw(right)}</Box>}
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
