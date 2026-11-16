# Token usage

Counted 2026-11-16 09:19 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-16T08:16:24.968Z to 2026-11-16T09:19:15.713Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 105 |
| Input, uncached | 232 |
| Input, written to cache | 296,365 |
| Input, read from cache | 16,005,388 |
| **Input, all** | **16,301,985** |
| **Output** (including thinking) | **137,940** |
| of which thinking | 87,366 |
| **Input + output** | **16,439,925** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-16 | 105 | 16,301,985 | 137,940 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-haiku-5-5 | 7 | 234,663 | 8,928 |
| claude-opus-5-5 | 98 | 16,067,322 | 129,012 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6.jsonl` | 98 | 16,067,322 | 129,012 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a601557b9d157ef72.jsonl` | 7 | 234,663 | 8,928 |
