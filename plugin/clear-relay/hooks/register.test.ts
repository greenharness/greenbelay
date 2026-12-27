import { expect, mock, test } from 'claude-code/testing'
import type { Engine, On } from 'claude-code/testing'

const PROMPT = 'continue with Phase 2 of docs/plans/x.md'
const LINE = `safe to /clear; next: \`${PROMPT}\``
const STATE_DIR = '/state'
const OPTIONS = { options: { stateDir: STATE_DIR } }
const COUNTDOWN_MS = 10_000
const TWO_MINUTES_MS = 120_000

type World = {
  clock: ReturnType<typeof mock.clock>
  files: Map<string, string>
  env: Map<string, string>
  commands: string[]
  runs: { command: string; args: string }[]
  submitted: string[]
  toasts: string[]
  logged: string[]
  session: { id: string; draft: string }
  // While set, a command run other than /clear waits for it: the host's queue.
  held: Promise<void> | undefined
  // While set, the UI log waits for it: a failure still being written.
  uiLogHeld: Promise<void> | undefined
}

type Refusals = { clear?: true; submit?: true; run?: true; stayAfterClear?: true }

// What the engine does beneath the plugin: a clock the test moves, a file
// system in memory, a /clear that ends the session and starts another.
function stage($test: Engine, on: On, refusals: Refusals = {}): World {
  const sessions = ['s1', 's2', 's3', 's4', 's5']
  const world: World = {
    clock: mock.clock(on, { now: 1_000_000 }),
    files: new Map(),
    env: new Map([['HOME', '/home/person']]),
    commands: [],
    runs: [],
    submitted: [],
    toasts: [],
    logged: [],
    session: { id: sessions[0] ?? 's1', draft: '' },
    held: undefined,
    uiLogHeld: undefined,
  }
  on('turn.complete', (_, e) => ({ text: e.answer }))
  on('turn.start', (_, e) => ({ turnId: e.turnId }))
  on('prompt.edit', (_, e) => ({ text: e.text, cursor: e.cursor }))
  on('session.end', (_, e) => ({ sessionId: e.sessionId }))
  on('session.id', () => ({ value: world.session.id }))
  on('session.cwd', () => ({ value: '/work/repo' }))
  on('env.get', (_, e) => ({ value: world.env.get(e.name) }))
  on('prompt.read', () => ({ value: { text: world.session.draft, cursor: 0 } }))
  on('command.register', () => {
    if (refusals.stayAfterClear && world.session.id !== 's1') throw new Error('register refused')
    return { value: { command: 'stay' } }
  })
  on('ui.toast', (_, e) => {
    world.toasts.push(e.text)
    return { value: undefined }
  })
  on('ui.status', () => ({ value: undefined }))
  on('ui.log', async (_, e) => {
    world.logged.push(e.text)
    if (world.uiLogHeld !== undefined) await world.uiLogHeld
    return { value: undefined }
  })
  on('fs.exists', (_, e) => ({ value: world.files.has(e.path) }))
  on('fs.read', (_, e) => ({ value: world.files.get(e.path) ?? '' }))
  on('fs.write', (_, e) => {
    world.files.set(e.path, e.text)
    return { value: undefined }
  })
  on('command.run', async (_, e) => {
    world.commands.push(e.command)
    if (e.command !== 'clear') {
      world.runs.push({ command: e.command, args: e.args })
      if (world.held !== undefined) await world.held
      if (refusals.run) throw new Error('command refused')
      return { text: '' }
    }
    if (refusals.clear) throw new Error('clear refused')
    const ended = world.session.id
    world.session.id = sessions[sessions.indexOf(ended) + 1] ?? 's9'
    await $test.session.end({
      reason: 'clear',
      sessionId: ended,
      resume: { sessionId: ended },
    } as never)
    return { text: '' }
  })
  on('prompt.submit', (_, e) => {
    if (refusals.submit) return { drop: 'refused' }
    world.submitted.push(e.text)
    return { text: e.text }
  })
  return world
}

function answer($: Engine, text: string, extra: object = {}) {
  return $.turn.complete({
    answer: text,
    reason: 'answer',
    durationMs: 1,
    isAborted: false,
    turnId: 't1',
    ...extra,
  } as never)
}

function logLines(world: World, id: string): { v?: number; event: string; cause?: string; session: string; cwd: string; prompt?: string; named?: unknown; successor?: string; failure?: { kind: string; detail?: string } }[] {
  const text = world.files.get(`${STATE_DIR}/clear-relay/${id}.jsonl`) ?? ''
  return text
    .split('\n')
    .filter(line => line !== '')
    .map(line => JSON.parse(line))
}

const events = (world: World, id: string) => logLines(world, id).map(l => l.event)

test('the line arms; after 10 s the relay runs clear, then submits', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, `Done.\n\n${LINE}\n`)
  expect(world.toasts[0]).toMatch(/^clear within 10 s \(type or \/stay to keep\)/)
  expect(world.toasts[0]).toContain(PROMPT.slice(0, 20))

  await world.clock.advance(COUNTDOWN_MS - 1)
  expect(world.commands).toEqual([])
  await world.clock.advance(1)
  expect(world.commands).toEqual(['clear'])
  expect(world.submitted).toEqual([PROMPT])
  expect(events(world, 's1')).toEqual(['arm', 'clear', 'submit'])
  expect(logLines(world, 's1')[0]?.cwd).toBe('/work/repo')
  expect(logLines(world, 's1')[2]?.named).toBeNull()
})

test('the submit line records the ticket a resume prompt names', OPTIONS, async ($, on) => {
  const world = stage($, on)
  const prompt = 'resume sre-agent cve-lane t20: bump the shared pin'
  await answer($, `Done.\n\nsafe to /clear; next: \`${prompt}\`\n`)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.submitted).toEqual([prompt])
  expect(logLines(world, 's1')[2]).toMatchObject({
    event: 'submit',
    named: { repo: 'sre-agent', programme: 'cve-lane', ticket: 't20' },
  })
})

test('a ticket id is the file stem relais prints, slug included', OPTIONS, async ($, on) => {
  const world = stage($, on)
  const prompt = 'resume decisions session-boundaries t26-sessions-claim-their-work: the week count'
  await answer($, `Done.\n\nsafe to /clear; next: \`${prompt}\`\n`)
  await world.clock.advance(COUNTDOWN_MS)
  expect(logLines(world, 's1')[2]).toMatchObject({
    event: 'submit',
    named: { repo: 'decisions', programme: 'session-boundaries', ticket: 't26-sessions-claim-their-work' },
  })
})

test('a prefixed ticket id is named too', OPTIONS, async ($, on) => {
  const world = stage($, on)
  const prompt = 'resume decisions agents-many-nodes an-t02-primary-node: pick the node'
  await answer($, `Done.\n\nsafe to /clear; next: \`${prompt}\`\n`)
  await world.clock.advance(COUNTDOWN_MS)
  expect(logLines(world, 's1')[2]).toMatchObject({
    event: 'submit',
    named: { repo: 'decisions', programme: 'agents-many-nodes', ticket: 'an-t02-primary-node' },
  })
})

test('a resume prompt whose third word is no ticket id names nothing', OPTIONS, async ($, on) => {
  const world = stage($, on)
  const prompt = 'resume homelab fix bug: the flapping link'
  await answer($, `Done.\n\nsafe to /clear; next: \`${prompt}\`\n`)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.submitted).toEqual([prompt])
  expect(logLines(world, 's1')[2]).toMatchObject({ event: 'submit', named: null })
})

// A driver's handoff names the programme to drive, never one ticket (ADR-0092).
async function submittedLine($: Engine, on: On, prompt: string) {
  const world = stage($, on)
  await answer($, `Done.\n\nsafe to /clear; next: \`${prompt}\`\n`)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.submitted).toEqual([prompt])
  return logLines(world, 's1')[2]
}

test('a drive prompt logs its programme and its ticket ids', OPTIONS, async ($, on) => {
  const line = await submittedLine($, on, 'resume decisions follow-ups drive: f117-greenrack-rename-leftovers, f119-x t08b')
  expect(line).toMatchObject({
    event: 'submit',
    named: { repo: 'decisions', programme: 'follow-ups', tickets: ['f117-greenrack-rename-leftovers', 'f119-x', 't08b'] },
  })
  expect(line?.named).not.toHaveProperty('ticket')
})

test('a one-ticket prompt has no tickets key', OPTIONS, async ($, on) => {
  const line = await submittedLine($, on, 'resume r s t08-x: gist')
  expect(line?.named).toEqual({ repo: 'r', programme: 's', ticket: 't08-x' })
  expect(line?.named).not.toHaveProperty('tickets')
})

// One test per prompt: `stage` registers the hooks once per test.
const DRIVE_LISTS: [string, string[]][] = [
  ['t1', ['t1']],
  ['t1,t2', ['t1', 't2']],
  ['t1 ,t2', ['t1', 't2']],
  ['t1,t1 t2', ['t1', 't2']],
  ['t1,t2 t3', ['t1', 't2', 't3']],
  ['t1,t1', ['t1']],
  ['t1 ', ['t1']],
]
for (const [ids, tickets] of DRIVE_LISTS) {
  test(`a drive list ${JSON.stringify(ids)} names ${tickets.join(' and ')}`, OPTIONS, async ($, on) => {
    const line = await submittedLine($, on, `resume r s drive: ${ids}`)
    expect(line?.named).toEqual({ repo: 'r', programme: 's', tickets })
  })
}

for (const ids of ['', 't1,,t2', 't1, ,t2', 't1,', 't1 and more', 't1 more words', ',t1']) {
  test(`a drive list ${JSON.stringify(ids)} that is not all ticket stems names nothing`, OPTIONS, async ($, on) => {
    const line = await submittedLine($, on, `resume r s drive:${ids === '' ? '' : ` ${ids}`}`)
    expect(line).toMatchObject({ event: 'submit', named: null })
  })
}

test('the drive line the nudge quotes is read as a drive', OPTIONS, async ($, on) => {
  // clear_boundary.rs DRIVE_LINE (and its assert_drive_line test), placeholders filled
  const nudge = 'resume <repo> <slug> drive: <id>,<id>'
  const prompt = nudge.replace('<repo>', 'r').replace('<slug>', 's').replace('<id>', 't1').replace('<id>', 't2')
  expect((await submittedLine($, on, prompt))?.named).toEqual({ repo: 'r', programme: 's', tickets: ['t1', 't2'] })
})

// The two prompt forms of a size handoff (ADR-0083), as the greenbelay
// clear-at-boundary size Continue asks for them.
const SIZE_OPENING = 'size boundary at 450k: handing off mid-phase (off: git config --global greenbelay.clear-at-boundary.size-stance observe)'

test('a mid-phase size handoff in a programme arms and names its ticket', OPTIONS, async ($, on) => {
  const world = stage($, on)
  const prompt = 'resume greenbelay follow-ups t02-three-sessions-one-owner: mid-phase, the owner check'
  await answer($, `${SIZE_OPENING}\n\nHandoff committed.\n\nsafe to /clear; next: \`${prompt}\`\n`)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.submitted).toEqual([prompt])
  expect(logLines(world, 's1')[2]).toMatchObject({
    event: 'submit',
    named: { repo: 'greenbelay', programme: 'follow-ups', ticket: 't02-three-sessions-one-owner' },
  })
})

test('a mid-phase size handoff outside a programme arms and names nothing', OPTIONS, async ($, on) => {
  const world = stage($, on)
  const prompt = 'resume Phase 3: size kind; worktree /work/repo-wt-size, plan docs/plans/2026-11-23-p.md; read its ## Handoff'
  await answer($, `${SIZE_OPENING}\n\nHandoff committed.\n\nsafe to /clear; next: \`${prompt}\`\n`)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.submitted).toEqual([prompt])
  expect(logLines(world, 's1')[2]).toMatchObject({ event: 'submit', named: null })
})

// The park line of ADR-0078 keeps `safe to /clear` and is no near miss: it
// never matches the relay's `next:` pattern and says nothing.
test('a handoff line with no next: prompt (a park) never arms', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, 'Done.\n\nsafe to /clear; parked: next due 2026-11-24\n')
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual([])
  expect(world.submitted).toEqual([])
  expect(events(world, 's1')).toEqual([])
  expect(world.toasts).toEqual([])
})

// The 2026-11-19 miss: the line opened like a handoff and nothing said it did not arm.
const NEAR_MISSES: [string, string, string][] = [
  ['a bare prompt', 'safe to /clear; next: resume r s t17-x: go', 'the line is not next: followed by one backticked prompt'],
  ['text after the prompt', 'safe to /clear; next: `go` and more', 'the line is not next: followed by one backticked prompt'],
  ['an empty prompt', 'safe to /clear; next: ` `', 'the prompt is empty'],
  ['an overlong prompt', `safe to /clear; next: \`${'x'.repeat(2_001)}\``, 'the prompt is over 2000 characters'],
  ['a prompt over two lines', 'safe to /clear; next: `first\nsecond`', 'the handoff runs over several lines'],
  ['a prompt with a blank line inside', 'safe to /clear; next: `first\n\nsecond`', 'the handoff runs over several lines'],
  ['a prompt on the line after next:', 'safe to /clear; next:\n`go`', 'the handoff runs over several lines'],
  ['an indented prompt over two lines', '  safe to /clear; next: `first\n  second`', 'the handoff runs over several lines'],
]

for (const [name, line, reason] of NEAR_MISSES) {
  test(`a near-miss handoff line (${name}) logs and toasts why, and arms nothing`, OPTIONS, async ($, on) => {
    const world = stage($, on)
    await answer($, `Done.\n\n${line}\n`)
    await world.clock.advance(COUNTDOWN_MS)
    expect(world.commands).toEqual([])
    expect(world.submitted).toEqual([])
    expect(world.toasts).toEqual([`clear-relay: not armed, ${reason}`])
    expect(logLines(world, 's1')).toMatchObject([{ event: 'near-miss', reason }])
  })
}

// Text after the closing backtick, a fence included, may make the line a quotation.
const QUOTED: [string, string][] = [
  ['a handoff line before a last line that ends in a code span', 'safe to /clear; next: `go`\nThen run `ls`'],
  ['a several-line handoff in a code fence', '```\nsafe to /clear; next: `first\nsecond`\n```'],
]

for (const [name, text] of QUOTED) {
  test(`${name} is no near miss`, OPTIONS, async ($, on) => {
    const world = stage($, on)
    await answer($, text)
    await world.clock.advance(COUNTDOWN_MS)
    expect(world.commands).toEqual([])
    expect(world.toasts).toEqual([])
    expect(events(world, 's1')).toEqual([])
  })
}

test('enabled false: a near-miss line says nothing', { options: { stateDir: STATE_DIR, enabled: false } }, async ($, on) => {
  const world = stage($, on)
  await answer($, 'safe to /clear; next: resume r s t1: go')
  await answer($, 'safe to /clear; next: `first\nsecond`')
  expect(world.toasts).toEqual([])
  expect(events(world, 's1')).toEqual([])
})

test('a keystroke disarms', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  await $.prompt.edit({ origin: { kind: 'composer' }, text: 'x', cursor: 1, start: 0, end: 0, inputText: 'x' })
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual([])
  expect(logLines(world, 's1')[1]).toMatchObject({ event: 'disarm', cause: 'keystroke' })
})

test('a non-empty prompt box at the end of the countdown disarms', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  world.session.draft = 'half a thought'
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual([])
  expect(logLines(world, 's1')[1]).toMatchObject({ event: 'disarm', cause: 'typing' })
})

test('a submitted prompt disarms', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  await $.prompt.submit({ text: 'something else' })
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual([])
  expect(logLines(world, 's1')[1]).toMatchObject({ event: 'disarm', cause: 'prompt-submitted' })
})

test('a started turn disarms', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  await $.turn.start({ text: 'go', turnId: 't2' })
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual([])
  expect(logLines(world, 's1')[1]).toMatchObject({ event: 'disarm', cause: 'turn-started' })
})

test('/stay disarms', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  const stayed = await $.command.run({ command: 'stay' })
  expect(stayed.text).toContain('staying')
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual([])
  expect(logLines(world, 's1')[1]).toMatchObject({ event: 'disarm', cause: 'stay' })
})

test('an aborted turn, a subagent turn and a refusal do not arm', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE, { reason: 'aborted', isAborted: true })
  await answer($, LINE, { agentId: 'sub' })
  await answer($, LINE, { reason: 'refusal', refusal: { category: null, explanation: null } })
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.toasts).toEqual([])
  expect(world.commands).toEqual([])
})

test('a line that is not last, an empty or a multi-line prompt do not arm', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, `${LINE}\nand one more thing`)
  await answer($, 'safe to /clear; next: ``')
  await answer($, 'safe to /clear; next: `first\nsecond`')
  await answer($, `safe to /clear; next: \`${'x'.repeat(2_001)}\``)
  await world.clock.advance(COUNTDOWN_MS)
  // The empty, the multi-line and the overlong prompt are near misses: said, never armed.
  expect(world.toasts).toEqual([
    'clear-relay: not armed, the prompt is empty',
    'clear-relay: not armed, the handoff runs over several lines',
    'clear-relay: not armed, the prompt is over 2000 characters',
  ])
  expect(world.commands).toEqual([])
})

test('a refused clear toasts the prompt and does not submit', OPTIONS, async ($, on) => {
  const world = stage($, on, { clear: true })
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.submitted).toEqual([])
  expect(world.toasts.at(-1)).toContain(PROMPT)
  expect(events(world, 's1')).toEqual(['arm', 'failure'])
  expect(logLines(world, 's1')[1]).toMatchObject({
    failure: { kind: 'clear-refused' },
    prompt: PROMPT,
  })
})

test('a second line within 2 minutes does not arm', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual(['clear'])

  await world.clock.advance(TWO_MINUTES_MS - COUNTDOWN_MS - 1_000)
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual(['clear'])

  await world.clock.advance(TWO_MINUTES_MS)
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual(['clear', 'clear'])
})

test("the relay's own submit does not disarm it", OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.submitted).toEqual([PROMPT])
  expect(events(world, 's1')).toEqual(['arm', 'clear', 'submit'])
})

test("another plugin's submit during the countdown disarms", OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  await $.prompt.submit({ text: 'from elsewhere', origin: { kind: 'plugin', name: 'other' } } as never)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual([])
})

test('a refused submit after the clear toasts the prompt', OPTIONS, async ($, on) => {
  const world = stage($, on, { submit: true })
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual(['clear'])
  expect(world.toasts.at(-1)).toContain(PROMPT)
  expect(events(world, 's1')).toEqual(['arm', 'clear', 'failure'])
})

test('/stay works after a clear', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  await world.clock.advance(TWO_MINUTES_MS)
  await answer($, LINE)
  const stayed = await $.command.run({ command: 'stay' })
  expect(stayed.text).toContain('staying')
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual(['clear'])
})

test('enabled false never arms', { options: { enabled: false, stateDir: STATE_DIR } }, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.toasts).toEqual([])
  expect(world.commands).toEqual([])
})

test('a turn complete returns the answer unchanged', OPTIONS, async ($, on) => {
  stage($, on)
  const reply = await answer($, `text\n${LINE}`)
  expect(reply.text).toBe(`text\n${LINE}`)
})

test('two sessions each keep all their log lines', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  await $.command.run({ command: 'stay' })
  world.session.id = 'other'
  await world.clock.advance(TWO_MINUTES_MS)
  await answer($, LINE)
  await $.command.run({ command: 'stay' })
  expect(events(world, 's1')).toEqual(['arm', 'disarm'])
  expect(events(world, 'other')).toEqual(['arm', 'disarm'])
})

// Without a `stateDir` option the log goes where greenbelay keeps its state,
// found the way its settings::state_root() finds it.
const logPaths = (world: World) => [...world.files.keys()].filter(path => path.endsWith('.jsonl'))

test('no stateDir: the log is under ~/.local/state/greenbelay', { options: {} }, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  expect(logPaths(world)).toEqual(['/home/person/.local/state/greenbelay/clear-relay/s1.jsonl'])
})

test('no stateDir: XDG_STATE_HOME wins', { options: {} }, async ($, on) => {
  const world = stage($, on)
  world.env.set('XDG_STATE_HOME', '/xdg/state')
  world.env.set('CLAUDE_CONFIG_DIR', '/relocated')
  await answer($, LINE)
  expect(logPaths(world)).toEqual(['/xdg/state/greenbelay/clear-relay/s1.jsonl'])
})

test('no stateDir: a relocated Claude config keeps its state beside it', { options: {} }, async ($, on) => {
  const world = stage($, on)
  world.env.set('CLAUDE_CONFIG_DIR', '/relocated')
  await answer($, LINE)
  expect(logPaths(world)).toEqual(['/relocated/state/greenbelay/clear-relay/s1.jsonl'])
})

test('no stateDir: an empty XDG_STATE_HOME is ignored', { options: {} }, async ($, on) => {
  const world = stage($, on)
  world.env.set('XDG_STATE_HOME', '')
  await answer($, LINE)
  expect(logPaths(world)).toEqual(['/home/person/.local/state/greenbelay/clear-relay/s1.jsonl'])
})

test('no stateDir: an empty CLAUDE_CONFIG_DIR is ignored', { options: {} }, async ($, on) => {
  const world = stage($, on)
  world.env.set('CLAUDE_CONFIG_DIR', '')
  await answer($, LINE)
  expect(logPaths(world)).toEqual(['/home/person/.local/state/greenbelay/clear-relay/s1.jsonl'])
})

test('no stateDir: USERPROFILE stands in for a missing HOME', { options: {} }, async ($, on) => {
  const world = stage($, on)
  world.env.delete('HOME')
  world.env.set('USERPROFILE', '/users/person')
  await answer($, LINE)
  expect(logPaths(world)).toEqual(['/users/person/.local/state/greenbelay/clear-relay/s1.jsonl'])
})

test('no stateDir and no home at all: no log, no path at the root, and the relay still arms', { options: {} }, async ($, on) => {
  const world = stage($, on)
  world.env.delete('HOME')
  await answer($, LINE)
  expect(logPaths(world)).toEqual([])
  expect(world.toasts[0]).toMatch(/^clear within 10 s/)
})

test('no stateDir: an empty HOME falls through to USERPROFILE', { options: {} }, async ($, on) => {
  const world = stage($, on)
  world.env.set('HOME', '')
  world.env.set('USERPROFILE', '/users/person')
  await answer($, LINE)
  expect(logPaths(world)).toEqual(['/users/person/.local/state/greenbelay/clear-relay/s1.jsonl'])
})

const SLASH_PROMPT = "/loop Babysit the factory's ticket order"
const SLASH_LINE = `safe to /clear; next: \`${SLASH_PROMPT}\``

test('every line carries the log version', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(logLines(world, 's1').map(l => l.v)).toEqual([1, 1, 1])
})

test('the clear and submit lines name the session the clear left behind', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  const [arm, clear, submit] = logLines(world, 's1')
  expect(arm?.successor).toBeUndefined()
  expect(clear?.successor).toBe('s2')
  expect(submit?.successor).toBe('s2')
})

test('a slash prompt runs as its command after the clear, never as a submitted text', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, SLASH_LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.commands).toEqual(['clear', 'loop'])
  expect(world.runs).toEqual([{ command: 'loop', args: "Babysit the factory's ticket order" }])
  expect(world.submitted).toEqual([])
  expect(events(world, 's1')).toEqual(['arm', 'clear', 'submit'])
  expect(logLines(world, 's1')[2]).toMatchObject({ event: 'submit', named: null, successor: 's2' })
})

test('a bare slash prompt runs its command with no arguments', OPTIONS, async ($, on) => {
  const world = stage($, on)
  await answer($, 'safe to /clear; next: `/status`')
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.runs).toEqual([{ command: 'status', args: '' }])
})

for (const name of ['clear', 'reset', 'new', 'exit', 'quit', 'resume', 'continue', 'login', 'logout']) {
  test(`a /${name} prompt is never run by the relay`, OPTIONS, async ($, on) => {
    const world = stage($, on)
    await answer($, `safe to /clear; next: \`/${name} now\``)
    await world.clock.advance(COUNTDOWN_MS)
    expect(world.commands).toEqual(['clear'])
    expect(events(world, 's1')).toEqual(['arm', 'clear', 'failure'])
    expect(logLines(world, 's1')[2]).toMatchObject({
      failure: { kind: 'submit-dropped', detail: `a /${name} prompt is never run by the relay` },
      successor: 's2',
    })
  })
}

test('a refused command run is a failure naming the successor, also in the UI log', OPTIONS, async ($, on) => {
  const world = stage($, on, { run: true })
  await answer($, SLASH_LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(events(world, 's1')).toEqual(['arm', 'clear', 'submit', 'failure'])
  expect(logLines(world, 's1')[3]).toMatchObject({
    failure: { kind: 'submit-dropped' },
    prompt: SLASH_PROMPT,
    successor: 's2',
  })
  expect(world.logged.at(-1)).toContain(SLASH_PROMPT)
})

test("a handoff that ends the command's own turn arms while the run is still pending", OPTIONS, async ($, on) => {
  const world = stage($, on)
  let release = () => {}
  world.held = new Promise<void>(resolve => {
    release = resolve
  })
  await answer($, SLASH_LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(world.runs).toHaveLength(1)
  await world.clock.advance(TWO_MINUTES_MS)
  await answer($, LINE)
  expect(events(world, 's2')).toEqual(['arm'])
  release()
})

test('after a failure, the next turn settles the failed log once', OPTIONS, async ($, on) => {
  const world = stage($, on, { submit: true })
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(events(world, 's1')).toEqual(['arm', 'clear', 'failure'])
  await $.turn.start({ text: 'pasted', turnId: 't2' })
  await $.turn.start({ text: 'again', turnId: 't3' })
  expect(events(world, 's1')).toEqual(['arm', 'clear', 'failure', 'disarm'])
  expect(logLines(world, 's1')[3]).toMatchObject({ event: 'disarm', cause: 'moved-on' })
})

test('after a failure, a clear settles the failed log', OPTIONS, async ($, on) => {
  const world = stage($, on, { submit: true })
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  await $.session.end({ reason: 'clear', sessionId: 's2', resume: { sessionId: 's2' } } as never)
  expect(events(world, 's1')).toEqual(['arm', 'clear', 'failure', 'disarm'])
})

test('a failure before the clear is settled by the next turn too', OPTIONS, async ($, on) => {
  const world = stage($, on, { clear: true })
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  await $.turn.start({ text: 'pasted', turnId: 't2' })
  expect(events(world, 's1')).toEqual(['arm', 'failure', 'disarm'])
})

test('a refusal after the session moved on is written settled, and leaves the newer relay armed', OPTIONS, async ($, on) => {
  const world = stage($, on, { run: true })
  let release = () => {}
  world.held = new Promise<void>(resolve => {
    release = resolve
  })
  await answer($, SLASH_LINE)
  await world.clock.advance(COUNTDOWN_MS)
  await $.turn.start({ text: 'loop turn', turnId: 't2' })
  await world.clock.advance(TWO_MINUTES_MS)
  await answer($, LINE)
  expect(events(world, 's2')).toEqual(['arm'])
  release()
  await world.clock.advance(0)
  expect(events(world, 's1')).toEqual(['arm', 'clear', 'submit', 'failure', 'disarm'])
  expect(logLines(world, 's1')[4]).toMatchObject({ event: 'disarm', cause: 'moved-on' })
  await world.clock.advance(COUNTDOWN_MS)
  expect(events(world, 's2')).toEqual(['arm', 'clear', 'submit'])
})

test('a refusal after a turn and a clear is written settled', OPTIONS, async ($, on) => {
  const world = stage($, on, { run: true })
  let release = () => {}
  world.held = new Promise<void>(resolve => {
    release = resolve
  })
  await answer($, SLASH_LINE)
  await world.clock.advance(COUNTDOWN_MS)
  await $.turn.start({ text: 'loop turn', turnId: 't2' })
  await $.session.end({ reason: 'clear', sessionId: 's2', resume: { sessionId: 's2' } } as never)
  release()
  await world.clock.advance(0)
  expect(events(world, 's1')).toEqual(['arm', 'clear', 'submit', 'failure', 'disarm'])
})

test("a late refusal never takes the place of a newer failure's settlement", OPTIONS, async ($, on) => {
  const world = stage($, on, { run: true, submit: true })
  let release = () => {}
  world.held = new Promise<void>(resolve => {
    release = resolve
  })
  await answer($, SLASH_LINE)
  await world.clock.advance(COUNTDOWN_MS)
  await $.turn.start({ text: 'loop turn', turnId: 't2' })
  await world.clock.advance(TWO_MINUTES_MS)
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  expect(events(world, 's2')).toEqual(['arm', 'clear', 'failure'])

  release()
  await world.clock.advance(0)
  expect(events(world, 's1')).toEqual(['arm', 'clear', 'submit', 'failure', 'disarm'])
  expect(events(world, 's2')).toEqual(['arm', 'clear', 'failure'])

  await $.turn.start({ text: 'pasted', turnId: 't3' })
  expect(events(world, 's2')).toEqual(['arm', 'clear', 'failure', 'disarm'])
})

test('a /stay that cannot be declared after the clear names the successor', OPTIONS, async ($, on) => {
  const world = stage($, on, { stayAfterClear: true })
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  const failure = logLines(world, 's1').find(l => l.event === 'failure')
  expect(failure).toMatchObject({ failure: { kind: 'stay-unregistered' }, successor: 's2' })
})

test('a turn that starts while a failure is being written settles it at once', OPTIONS, async ($, on) => {
  const world = stage($, on, { submit: true })
  let release = () => {}
  world.uiLogHeld = new Promise<void>(resolve => {
    release = resolve
  })
  await answer($, LINE)
  await world.clock.advance(COUNTDOWN_MS)
  await $.turn.start({ text: 'pasted', turnId: 't2' })
  release()
  await world.clock.advance(0)
  expect(events(world, 's1')).toEqual(['arm', 'clear', 'failure', 'disarm'])
  expect(logLines(world, 's1')[3]).toMatchObject({ event: 'disarm', cause: 'moved-on' })
})
