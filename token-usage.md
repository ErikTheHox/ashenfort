# Token usage

Counted 2026-11-16 20:36 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-15T11:26:35.790Z to 2026-11-16T19:36:26.222Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 2,123 |
| Input, uncached | 4,758 |
| Input, written to cache | 8,547,761 |
| Input, read from cache | 893,115,871 |
| **Input, all** | **901,668,390** |
| **Output** (including thinking) | **2,961,350** |
| of which thinking | 1,303,470 |
| **Input + output** | **904,629,740** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-15 | 619 | 347,290,628 | 1,464,252 |
| 2026-11-16 | 1,504 | 554,377,762 | 1,497,098 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-fable-5-2 | 496 | 221,813,667 | 1,234,473 |
| claude-haiku-5-5 | 7 | 234,663 | 8,928 |
| claude-opus-5-5 | 1,620 | 679,620,060 | 1,717,949 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6.jsonl` | 872 | 421,714,547 | 1,014,428 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a2b7bc897f2c44ac1.jsonl` | 24 | 4,334,417 | 28,929 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a52461df67aa98706.jsonl` | 32 | 4,433,555 | 33,611 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a601557b9d157ef72.jsonl` | 7 | 234,663 | 8,928 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a90c6ca451d9c7d61.jsonl` | 32 | 2,677,121 | 18,010 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8.jsonl` | 1,139 | 467,421,339 | 1,806,560 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8/subagents/agent-ae6d8a4a5050d9878.jsonl` | 17 | 852,748 | 50,884 |
