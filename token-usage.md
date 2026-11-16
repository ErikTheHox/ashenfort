# Token usage

Counted 2026-11-16 17:50 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-16T08:16:24.968Z to 2026-11-16T17:50:52.253Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 935 |
| Input, uncached | 2,018 |
| Input, written to cache | 3,309,229 |
| Input, read from cache | 407,981,015 |
| **Input, all** | **411,292,262** |
| **Output** (including thinking) | **1,072,942** |
| of which thinking | 503,666 |
| **Input + output** | **412,365,204** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-16 | 935 | 411,292,262 | 1,072,942 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-fable-5-2 | 176 | 66,074,848 | 225,685 |
| claude-haiku-5-5 | 7 | 234,663 | 8,928 |
| claude-opus-5-5 | 752 | 344,982,751 | 838,329 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6.jsonl` | 840 | 399,612,506 | 983,464 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a2b7bc897f2c44ac1.jsonl` | 24 | 4,334,417 | 28,929 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a52461df67aa98706.jsonl` | 32 | 4,433,555 | 33,611 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a601557b9d157ef72.jsonl` | 7 | 234,663 | 8,928 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a90c6ca451d9c7d61.jsonl` | 32 | 2,677,121 | 18,010 |
