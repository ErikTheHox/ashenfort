# Token usage

Counted 2026-11-16 10:18 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-16T08:16:24.968Z to 2026-11-16T10:18:22.829Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 248 |
| Input, uncached | 554 |
| Input, written to cache | 557,583 |
| Input, read from cache | 73,979,693 |
| **Input, all** | **74,537,830** |
| **Output** (including thinking) | **309,497** |
| of which thinking | 177,941 |
| **Input + output** | **74,847,327** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-16 | 248 | 74,537,830 | 309,497 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-haiku-5-5 | 7 | 234,663 | 8,928 |
| claude-opus-5-5 | 241 | 74,303,167 | 300,569 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6.jsonl` | 241 | 74,303,167 | 300,569 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a601557b9d157ef72.jsonl` | 7 | 234,663 | 8,928 |
