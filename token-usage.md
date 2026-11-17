# Token usage

Counted 2026-11-17 12:11 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-15T11:26:35.790Z to 2026-11-17T12:11:12.990Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 2,713 |
| Input, uncached | 5,980 |
| Input, written to cache | 9,857,796 |
| Input, read from cache | 1,184,862,409 |
| **Input, all** | **1,194,726,185** |
| **Output** (including thinking) | **3,697,658** |
| of which thinking | 1,624,683 |
| **Input + output** | **1,198,423,843** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-15 | 619 | 347,290,628 | 1,464,252 |
| 2026-11-16 | 1,665 | 633,005,838 | 1,691,940 |
| 2026-11-17 | 429 | 214,429,719 | 541,466 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-fable-5-2 | 496 | 221,813,667 | 1,234,473 |
| claude-haiku-5-5 | 7 | 234,663 | 8,928 |
| claude-opus-5-5 | 2,210 | 972,677,855 | 2,454,257 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/531b34f1-6237-4ae7-a79e-4f5223fb7053.jsonl` | 429 | 214,429,719 | 541,466 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6.jsonl` | 872 | 421,714,547 | 1,014,428 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a2b7bc897f2c44ac1.jsonl` | 24 | 4,334,417 | 28,929 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a52461df67aa98706.jsonl` | 32 | 4,433,555 | 33,611 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a601557b9d157ef72.jsonl` | 7 | 234,663 | 8,928 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a90c6ca451d9c7d61.jsonl` | 32 | 2,677,121 | 18,010 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8.jsonl` | 1,300 | 546,049,415 | 2,001,402 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8/subagents/agent-ae6d8a4a5050d9878.jsonl` | 17 | 852,748 | 50,884 |
