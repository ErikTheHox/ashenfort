# Token usage

Counted 2026-11-16 13:31 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-16T08:16:24.968Z to 2026-11-16T13:31:29.989Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 715 |
| Input, uncached | 1,540 |
| Input, written to cache | 2,079,065 |
| Input, read from cache | 294,483,710 |
| **Input, all** | **296,564,315** |
| **Output** (including thinking) | **833,212** |
| of which thinking | 421,127 |
| **Input + output** | **297,397,527** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-16 | 715 | 296,564,315 | 833,212 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-fable-5-2 | 103 | 31,898,252 | 133,019 |
| claude-haiku-5-5 | 7 | 234,663 | 8,928 |
| claude-opus-5-5 | 605 | 264,431,400 | 691,265 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6.jsonl` | 620 | 284,884,559 | 743,734 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a2b7bc897f2c44ac1.jsonl` | 24 | 4,334,417 | 28,929 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a52461df67aa98706.jsonl` | 32 | 4,433,555 | 33,611 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a601557b9d157ef72.jsonl` | 7 | 234,663 | 8,928 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a90c6ca451d9c7d61.jsonl` | 32 | 2,677,121 | 18,010 |
