+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
due = "2026-11-30"
+++
# Did the 1-hour prompt-cache TTL cut the re-cache cost after idle gaps

## Question

`promptCacheTtl: "1h"` was set in `settings.json` on 2026-11-23. Did it cut
what sessions pay to write their cache again after an idle gap?

## Count

Rerun `~/.local/state/sess-audit/tokscan/gap.py` over the week since. The
30-day baseline: $13.4k of re-cache after gaps over 5 minutes, $1.6k after
gaps over 55 minutes. Expected: the 5-to-55-minute share mostly gone.

Filed from inbox line 8efa358a (2026-11-23).

## Resolution

gist: the 1-hour TTL took effect on 2026-11-24 and re-cache after gaps over 5 minutes fell about 88% ($4.9k to $0.59k per 13-14 days, Opus, at the 5-minute rate), but cache-write volume fell as much, so the share did not shift and the cut is not proven to be the TTL's.

Counted 2026-12-05 with `gap.py` adapted to a date window and the buckets
under 5 min, 5-55 min and over 55 min (same Opus, writes over 100k tokens,
$6.25 per million, subagents excluded).

| Window | Gaps 5-55 min | Gaps over 55 min | Gaps over 5 min | All writes |
|---|---|---|---|---|
| 2026-11-09 to 11-22 (before) | $4.3k (75%) | $0.55k (10%) | $4.9k | $5.7k |
| 2026-11-23 to 12-05 (after) | $0.44k (63%) | $0.14k (21%) | $0.59k | $0.70k |

- The setting is live: from 2026-11-24 every Opus cache write in the
  transcripts is `ephemeral_1h` (5-minute writes: 0), against 5-minute only
  before 2026-11-10.
- The expected result, the 5-55 minute share mostly gone, did not show: it
  is 63% of the after-window's writes, against 75% before. The dollars fell
  because everything fell: all cache writes dropped from about 5.7k to 0.7k
  per two weeks, and daily write volume from 100-200M tokens (11-12 to
  11-16) to 6-34M. A drop in how much the sessions were used is mixed in,
  and this count cannot separate it from the TTL.
- Cost caveat: a 1-hour write costs 2x input, not 1.25x. Repriced at
  $10 per million, the after-window is about $1.1k, still about 80% under.
- Not settled: whether the TTL cut re-caching per session. That needs
  writes per active hour, or the same count on a window of similar use.
  Filed as a follow-up only if the person wants it; the setting stays.
