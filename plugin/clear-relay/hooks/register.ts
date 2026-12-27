import type { Hook, Register, Timer } from 'claude-code'

// The handoff line an answer ends with: safe to /clear; next: `<prompt>`
const HANDOFF = /^safe to \/clear; next: `(.+)`$/

const COUNTDOWN_MS = 10_000
const CLEAR_WAIT_MS = 5_000
const MIN_GAP_MS = 120_000
const MAX_PROMPT_CHARS = 2_000
const SHOWN_PROMPT_CHARS = 30
const FAILURE_TOAST_MS = 60_000

type Engine = Parameters<Hook<'turn.complete'>>[0]

type Relay = {
  prompt: string
  sessionId: string
  cwd: string
  // The session the clear left behind: the same process under its new id.
  // Set once the clear has ended; a reader follows it to the live session.
  successor?: string
}

// The log's format version, on every line: relais reads `successor` only at
// this version (ADR-0088). A change a reader would misread bumps it.
const LOG_VERSION = 1

// A prompt that is one slash command: its name, then everything after it, as
// typed. The host refuses to submit such a text: it runs through
// `$.command.run` instead.
const SLASH = /^\/([A-Za-z0-9][\w:-]*)(?:\s+([\s\S]*))?$/

/** A relay past its clear: the session it left behind is known. */
type ClearedRelay = Relay & { successor: string }

// Commands a relay never runs: each would clear the session again, end it,
// swap it for another, or change who is signed in, with nobody watching.
const REFUSED_COMMANDS = new Set(['clear', 'reset', 'new', 'exit', 'quit', 'resume', 'continue', 'login', 'logout'])

type State =
  | { kind: 'idle' }
  | { kind: 'armed'; relay: Relay; timer: Timer }
  | { kind: 'firing'; relay: Relay }

type DisarmCause =
  | 'keystroke'
  | 'typing'
  | 'prompt-submitted'
  | 'turn-started'
  | 'stay'
  | 'other-ending'
  | 'cleared-by-person'
  | 'moved-on'

type RelayFailure =
  | { kind: 'clear-refused'; detail: string }
  | { kind: 'clear-timeout' }
  | { kind: 'submit-dropped'; detail: string }
  | { kind: 'stay-unregistered'; detail: string }
  | { kind: 'threw'; detail: string }

// A ticket's id is its file's stem, as relais prints it: an optional prefix, a
// letter and digits, an optional letter, then slug words
// (`t26-sessions-claim-their-work`, `t08b`, `an-t01-state-inventory`).
// holds-until: every ticket stem matches this shape (321 of 321 on
// 2026-11-19); a new id scheme in relais widens it, and both patterns below
const STEM = String.raw`(?:[a-z]+-)?[a-z]\d+[a-z]?(?:-[a-z0-9]+)*`

// Between two ids of a drive line: at most one comma, with or without spaces, or
// spaces alone. The match and the split share it, so they cannot drift.
const SEP = String.raw`\s*,\s*|\s+`

// A handoff prompt that names one programme ticket (ADR-0078):
// `resume <repo> <programme> <ticket>: <gist>`. Three other words before a
// colon name no ticket.
const NAMED = new RegExp(String.raw`^resume (?<repo>[^\s:]+) (?<programme>[^\s:]+) (?<ticket>${STEM}):`)

// A driver's handoff prompt (ADR-0092): `resume <repo> <programme> drive:
// <ticket ids>`, the ids ticket stems separated by one comma or by spaces. The whole
// remainder must be stems: trailing prose, a dangling comma or any other token
// names nothing, never a partial list.
const DRIVE = new RegExp(
  String.raw`^resume (?<repo>[^\s:]+) (?<programme>[^\s:]+) drive: (?<ids>${STEM}(?:(?:${SEP})${STEM})*)\s*$`,
)

// `ticket` and `tickets` exclude each other by `?: never` rather than a tag, so a
// one-ticket line keeps its logged shape.
/** The work a submitted prompt names: one ticket, or a drive's tickets; `null` for any other prompt. */
type Named =
  | { repo: string; programme: string; ticket: string; tickets?: never }
  | { repo: string; programme: string; tickets: string[]; ticket?: never }
  | null

/** One line of the relay's log. A failure carries the prompt, so it can be pasted from the log. */
type LogEntry =
  | { event: 'arm' }
  | { event: 'clear'; successor: string }
  | { event: 'submit'; named: Named; successor: string }
  | { event: 'disarm'; cause: DisarmCause }
  | { event: 'failure'; failure: RelayFailure; prompt: string; successor?: string }
  | { event: 'near-miss'; reason: string }

/** The log of a relay whose prompt was never sent, to settle once the session moves on. */
type Unsettled = Pick<Relay, 'sessionId' | 'cwd'>

/**
 * What one registration of the module holds. `register` creates it and every
 * helper takes it: the hooks compiler wants the functions `$` is passed to at
 * the top of the file, so the state travels as this argument instead.
 */
type Relayer = {
  readonly isEnabled: boolean
  readonly stateDir: string
  state: State
  lastFiredAt: number | undefined
  clearEnded: (() => void) | undefined
  // The failed relay whose log still ends in `failure`: the next turn or
  // clear in this process appends `disarm` `moved-on`, so a reader of the log
  // (the relais watch) never takes it for a stuck relay once the session has
  // gone on, under whatever id a later clear gives it.
  unsettled: Unsettled | undefined
  // Turns started and clears ended in this process: a late failure compares
  // it with its value at dispatch to tell that the session already moved on.
  moves: number
  // One write chain per log file: the file is read and rewritten whole, so two
  // overlapping writes would each drop the other's line.
  readonly writes: Map<string, Promise<void>>
}

/** The answer's last non-blank line, trimmed. */
function lastLine(answer: string): string | undefined {
  const lines = answer.split('\n').filter(line => line.trim() !== '')
  return lines[lines.length - 1]?.trim()
}

/** The handoff prompt, or undefined when the answer's last line is not a handoff line. */
function handoffPrompt(answer: string): string | undefined {
  const last = lastLine(answer)
  const prompt = last === undefined ? undefined : HANDOFF.exec(last)?.[1]

  return prompt !== undefined &&
    prompt.trim() !== '' &&
    prompt.length <= MAX_PROMPT_CHARS
    ? prompt
    : undefined
}

const NEAR_MISS_OPENING = 'safe to /clear; next:'

// A handoff whose one backticked prompt ends the answer, wherever its lines
// break. Another backtick inside or after it may make it a quotation: no match.
const HANDOFF_AT_END = /(?:^|\n)[ \t]*safe to \/clear; next:\s*`[^`]*`$/

/**
 * Why the handoff that ends the answer did not arm the relay; undefined when it
 * is no near miss (a match, or an answer that ends another way).
 */
function nearMiss(answer: string): string | undefined {
  const last = lastLine(answer)
  if (last === undefined || handoffPrompt(answer) !== undefined) return undefined
  if (!last.startsWith(NEAR_MISS_OPENING)) {
    // The last line does not open the handoff, so a match opens on an earlier one.
    return HANDOFF_AT_END.test(answer.trimEnd()) ? 'the handoff runs over several lines' : undefined
  }
  const prompt = HANDOFF.exec(last)?.[1]
  if (prompt === undefined) {
    const rest = last.slice(NEAR_MISS_OPENING.length).trim()
    return rest === '' || /^`\s*`?$/.test(rest)
      ? 'the prompt is empty'
      : 'the line is not next: followed by one backticked prompt'
  }
  return prompt.trim() === '' ? 'the prompt is empty' : `the prompt is over ${MAX_PROMPT_CHARS} characters`
}

/**
 * The work the prompt names, recorded so a count can tell a relay that named
 * one ticket, or a drive, from an open-ended one. Recorded only: nothing is
 * refused on it.
 */
function namedWork(prompt: string): Named {
  const drive = DRIVE.exec(prompt)?.groups
  if (drive?.repo !== undefined && drive.programme !== undefined && drive.ids !== undefined) {
    const tickets = [...new Set(drive.ids.split(new RegExp(SEP)))]
    return { repo: drive.repo, programme: drive.programme, tickets }
  }
  const groups = NAMED.exec(prompt)?.groups
  return groups?.repo !== undefined && groups.programme !== undefined && groups.ticket !== undefined
    ? { repo: groups.repo, programme: groups.programme, ticket: groups.ticket }
    : null
}

function shown(prompt: string): string {
  return prompt.length > SHOWN_PROMPT_CHARS
    ? `${prompt.slice(0, SHOWN_PROMPT_CHARS - 1)}…`
    : prompt
}

function describe(failure: RelayFailure): string {
  switch (failure.kind) {
    case 'clear-refused':
      return `/clear was refused (${failure.detail})`
    case 'clear-timeout':
      return `the session did not end within ${CLEAR_WAIT_MS / 1000} s of /clear`
    case 'submit-dropped':
      return `the prompt was refused (${failure.detail})`
    case 'stay-unregistered':
      return `/stay was not registered (${failure.detail})`
    case 'threw':
      return `the relay failed (${failure.detail})`
  }
}

// The directory greenbelay keeps its state in when `stateDir` is not set, the
// way its settings::state_root() finds it: the XDG state home, else a `state`
// directory beside a relocated Claude config, else ~/.local/state under HOME or
// USERPROFILE. With none of them there is no place to keep a log: `undefined`.
async function defaultStateDir($: Engine): Promise<string | undefined> {
  const xdg = (await $.env.get('XDG_STATE_HOME')) ?? ''
  if (xdg !== '') return `${xdg}/greenbelay`

  const config = (await $.env.get('CLAUDE_CONFIG_DIR')) ?? ''
  if (config !== '') return `${config}/state/greenbelay`

  const nonEmpty = (value: string | undefined) => (value === '' ? undefined : value)
  const home = nonEmpty(await $.env.get('HOME')) ?? nonEmpty(await $.env.get('USERPROFILE')) ?? ''
  return home !== '' ? `${home}/.local/state/greenbelay` : undefined
}

async function logFile($: Engine, relayer: Relayer, sessionId: string): Promise<string | undefined> {
  const base = relayer.stateDir !== '' ? relayer.stateDir : await defaultStateDir($)

  return base === undefined ? undefined : `${base}/clear-relay/${sessionId}.jsonl`
}

async function log($: Engine, relayer: Relayer, relay: Pick<Relay, 'sessionId' | 'cwd'>, entry: LogEntry): Promise<void> {
  const file = await logFile($, relayer, relay.sessionId)
  if (file === undefined) {
    // The log is a record: with nowhere to keep it, say so and go on.
    await $.ui.log('clear-relay: no state directory (set stateDir, XDG_STATE_HOME or HOME): the log is not kept')
    return
  }
  const line = JSON.stringify({
    v: LOG_VERSION,
    ...entry,
    session: relay.sessionId,
    cwd: relay.cwd,
    time: await $.clock.now(),
  })
  const previous = relayer.writes.get(file) ?? Promise.resolve()
  // The log is a record: a failed write is said in the UI log and never stops the relay.
  const written = previous
    .then(async () => {
      const before = (await $.fs.exists(file)) ? await $.fs.read(file) : ''
      await $.fs.write(file, `${before}${line}\n`)
    })
    .catch(error => $.ui.log(`clear-relay: log write to ${file} failed (${String(error)})`))
  relayer.writes.set(file, written)
  await written
}

async function disarm($: Engine, relayer: Relayer, cause: DisarmCause): Promise<void> {
  if (relayer.state.kind !== 'armed') return
  const { relay, timer } = relayer.state
  timer.cancel()
  relayer.state = { kind: 'idle' }
  $.ui.status(undefined)
  await log($, relayer, relay, { event: 'disarm', cause })
}

async function reportNearMiss($: Engine, relayer: Relayer, reason: string): Promise<void> {
  $.ui.toast(`clear-relay: not armed, ${reason}`, { timeoutMs: FAILURE_TOAST_MS })
  const relay = { sessionId: await $.session.id(), cwd: await $.session.cwd() }
  await log($, relayer, relay, { event: 'near-miss', reason })
}

/** No countdown and no status line: the relay waits for the next handoff. */
function goIdle($: Engine, relayer: Relayer): void {
  relayer.state = { kind: 'idle' }
  $.ui.status(undefined)
}

/**
 * Says and logs a relay whose prompt was not sent, touching no relay state.
 * When the session already moved on since `movesSince` (a turn or a clear
 * came while the failure was pending or being written), the log is settled at
 * once; else the next turn or clear settles it.
 */
async function report(
  $: Engine,
  relayer: Relayer,
  relay: Relay,
  failure: RelayFailure,
  movesSince: number,
): Promise<void> {
  const file = await logFile($, relayer, relay.sessionId)
  const said = `clear-relay: ${describe(failure)}. Paste this to carry on (also in ${file}): ${relay.prompt}`
  $.ui.toast(said, { timeoutMs: FAILURE_TOAST_MS })
  await $.ui.log(said) // outlasts the toast
  await log($, relayer, relay, {
    event: 'failure',
    failure,
    prompt: relay.prompt,
    ...(relay.successor === undefined ? {} : { successor: relay.successor }),
  })
  const failed = { sessionId: relay.sessionId, cwd: relay.cwd }
  // No await between the check and the slot: a move cannot slip between them.
  if (relayer.moves !== movesSince) {
    await log($, relayer, failed, { event: 'disarm', cause: 'moved-on' })
    return
  }
  relayer.unsettled = failed
}

/** A failure while the relay still fires: it goes idle, then reports. */
async function fail($: Engine, relayer: Relayer, relay: Relay, failure: RelayFailure): Promise<void> {
  const movesSince = relayer.moves
  goIdle($, relayer)
  await report($, relayer, relay, failure, movesSince)
}

/** Appends `disarm` `moved-on` to the log of a failed relay, once. */
async function settle($: Engine, relayer: Relayer): Promise<void> {
  const unsettled = relayer.unsettled
  if (unsettled === undefined) return
  relayer.unsettled = undefined
  await log($, relayer, unsettled, { event: 'disarm', cause: 'moved-on' })
}

/** A turn started or a clear ended: the session moved on from any failed relay. */
async function moved($: Engine, relayer: Relayer): Promise<void> {
  relayer.moves += 1
  await settle($, relayer)
}

/**
 * Runs a slash prompt as its command. The host queues the run until the
 * session is idle and may resolve it only after the command's own turn, so
 * the relay goes idle and logs the dispatch first: that turn's handoff can
 * arm. A refusal reports against the moves counted at dispatch, so one that
 * comes after the session moved on is logged settled at once, and it never
 * touches the newer state or the slot of a newer failure.
 */
async function runCommand(
  $: Engine,
  relayer: Relayer,
  relay: ClearedRelay,
  name: string,
  args: string,
): Promise<void> {
  goIdle($, relayer)
  const movesAtDispatch = relayer.moves
  await log($, relayer, relay, { event: 'submit', named: null, successor: relay.successor })
  try {
    await $.command.run({ command: name, args })
  } catch (error) {
    await report($, relayer, relay, { kind: 'submit-dropped', detail: String(error) }, movesAtDispatch)
  }
}

function waitForClear($: Engine, relayer: Relayer): { ended: Promise<boolean>; stop: () => void } {
  let timer: Timer | undefined
  const ended = new Promise<boolean>(resolve => {
    relayer.clearEnded = () => resolve(true)
    timer = $.clock.after(CLEAR_WAIT_MS, () => resolve(false))
  })

  return {
    ended,
    stop: () => {
      timer?.cancel()
      relayer.clearEnded = undefined
    },
  }
}

async function fire($: Engine, relayer: Relayer): Promise<void> {
  if (relayer.state.kind !== 'armed') return
  const { relay } = relayer.state
  relayer.state = { kind: 'firing', relay }
  // The relay as far as it got: past the clear, a failure names the successor.
  let current: Relay = relay

  try {
    const box = await $.prompt.read()
    if (box.text.trim() !== '') {
      relayer.state = { kind: 'idle' }
      $.ui.status(undefined)
      await log($, relayer, relay, { event: 'disarm', cause: 'typing' })
      return
    }
    relayer.lastFiredAt = await $.clock.now()

    const wait = waitForClear($, relayer)
    try {
      await $.command.run({ command: 'clear' })
    } catch (error) {
      wait.stop()
      await fail($, relayer, relay, { kind: 'clear-refused', detail: String(error) })
      return
    }
    const isCleared = await wait.ended
    wait.stop()
    if (!isCleared) {
      await fail($, relayer, relay, { kind: 'clear-timeout' })
      return
    }
    const cleared: ClearedRelay = { ...relay, successor: await $.session.id() }
    current = cleared
    relayer.state = { kind: 'firing', relay: cleared }
    await log($, relayer, cleared, { event: 'clear', successor: cleared.successor })
    await declareStay($, relayer, cleared)

    const slash = SLASH.exec(cleared.prompt)
    if (slash?.[1] !== undefined) {
      const name = slash[1]
      if (REFUSED_COMMANDS.has(name)) {
        await fail($, relayer, cleared, { kind: 'submit-dropped', detail: `a /${name} prompt is never run by the relay` })
        return
      }
      await runCommand($, relayer, cleared, name, slash[2] ?? '')
      return
    }

    const submitted = await $.prompt.submit({ text: cleared.prompt })
    if (submitted.drop !== undefined) {
      await fail($, relayer, cleared, { kind: 'submit-dropped', detail: String(submitted.drop) })
      return
    }
    goIdle($, relayer)
    await log($, relayer, cleared, { event: 'submit', named: namedWork(cleared.prompt), successor: cleared.successor })
  } catch (error) {
    await fail($, relayer, current, { kind: 'threw', detail: String(error) })
  }
}

// No session.start follows a /clear, so the command is declared at every arm
// and again after a clear; declaring a name again replaces it.
async function declareStay($: Engine, relayer: Relayer, relay: Relay): Promise<void> {
  await $.command
    .register({
      name: 'stay',
      description: 'Keep this session: cancel the pending clear.',
    })
    .catch(error =>
      log($, relayer, relay, {
        event: 'failure',
        failure: { kind: 'stay-unregistered', detail: String(error) },
        prompt: relay.prompt,
        ...(relay.successor === undefined ? {} : { successor: relay.successor }),
      }),
    )
}

async function arm($: Engine, relayer: Relayer, prompt: string): Promise<void> {
  const box = await $.prompt.read()
  if (box.text.trim() !== '') return
  const now = await $.clock.now()
  if (relayer.lastFiredAt !== undefined && now - relayer.lastFiredAt < MIN_GAP_MS) return

  const relay: Relay = {
    prompt,
    sessionId: await $.session.id(),
    cwd: await $.session.cwd(),
  }
  // The way out first, so a cut line still says how to keep the session.
  const text = `clear within 10 s (type or /stay to keep), then: ${shown(prompt)}`
  const timer = $.clock.after(COUNTDOWN_MS, () => {
    void fire($, relayer)
  })
  relayer.state = { kind: 'armed', relay, timer }
  $.ui.toast(text, { timeoutMs: COUNTDOWN_MS })
  $.ui.status(text)
  await log($, relayer, relay, { event: 'arm' })

  await declareStay($, relayer, relay)
}

export const register: Register = (on, options) => {
  const relayer: Relayer = {
    // plugin.json types `enabled` as a boolean, and the engine refuses any other value.
    isEnabled: options.enabled !== false,
    stateDir: typeof options.stateDir === 'string' ? options.stateDir : '',
    state: { kind: 'idle' },
    lastFiredAt: undefined,
    clearEnded: undefined,
    unsettled: undefined,
    moves: 0,
    writes: new Map(),
  }

  on('turn.complete', async ($, e, next) => {
    const completion = await next(e)
    if (e.agentId !== undefined || relayer.state.kind === 'firing') return completion

    try {
      const prompt = e.reason === 'answer' ? handoffPrompt(e.answer) : undefined
      if (prompt === undefined) {
        await disarm($, relayer, 'other-ending')
        const reason = e.reason === 'answer' ? nearMiss(e.answer) : undefined
        if (reason !== undefined && relayer.isEnabled && relayer.state.kind === 'idle') {
          await reportNearMiss($, relayer, reason)
        }
      } else if (relayer.isEnabled && relayer.state.kind === 'idle') {
        await arm($, relayer, prompt)
      }
    } catch (error) {
      $.ui.log(`clear-relay: ${String(error)}`) // the answer stands whatever the relay does
    }

    return completion
  })

  on('prompt.edit', async ($, e, next) => {
    if (relayer.state.kind === 'armed') await disarm($, relayer, 'keystroke')

    return next(e)
  })

  on('prompt.submit', async ($, e, next) => {
    // The relay submits only while firing, which no disarm reaches; the origin
    // check also covers its own submit arriving after the state moved on.
    const isOwn = e.origin?.kind === 'plugin' && e.origin.name === $.plugin.name
    if (!isOwn && relayer.state.kind === 'armed') await disarm($, relayer, 'prompt-submitted')

    return next(e)
  })

  on('turn.start', async ($, e, next) => {
    if (e.agentId === undefined) await moved($, relayer)
    if (relayer.state.kind === 'armed') await disarm($, relayer, 'turn-started')

    return next(e)
  })

  on('command.run', { command: 'stay' }, async $ => {
    if (relayer.state.kind === 'armed') {
      await disarm($, relayer, 'stay')

      return { text: 'clear-relay: staying in this session.' }
    }

    return { text: 'clear-relay: nothing to cancel.' }
  })

  on('session.end', async ($, e, next) => {
    if (e.reason === 'clear') {
      await moved($, relayer)
      if (relayer.state.kind === 'armed') await disarm($, relayer, 'cleared-by-person')
      else relayer.clearEnded?.()
    }

    return next(e)
  })
}
