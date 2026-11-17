# Token usage

Counted 2026-11-17 21:48 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-15T11:26:35.790Z to 2026-11-17T21:47:47.468Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 3,864 |
| Input, uncached | 8,434 |
| Input, written to cache | 12,932,464 |
| Input, read from cache | 1,601,951,111 |
| **Input, all** | **1,614,892,009** |
| **Output** (including thinking) | **4,731,326** |
| of which thinking | 1,977,042 |
| **Input + output** | **1,619,623,335** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-15 | 619 | 347,290,628 | 1,464,252 |
| 2026-11-16 | 1,676 | 640,583,110 | 1,698,054 |
| 2026-11-17 | 1,569 | 627,018,271 | 1,569,020 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-fable-5-2 | 496 | 221,813,667 | 1,234,473 |
| claude-haiku-5-5 | 14 | 485,508 | 28,972 |
| claude-opus-5-5 | 3,354 | 1,392,592,834 | 3,467,881 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/531b34f1-6237-4ae7-a79e-4f5223fb7053.jsonl` | 429 | 214,429,719 | 541,466 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6.jsonl` | 1,442 | 737,332,136 | 1,578,945 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a2b7bc897f2c44ac1.jsonl` | 24 | 4,334,417 | 28,929 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a2c3cfdcf4334d056.jsonl` | 19 | 1,279,105 | 9,367 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a4bcd01d799927ec4.jsonl` | 39 | 2,150,551 | 16,751 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a52461df67aa98706.jsonl` | 32 | 4,433,555 | 33,611 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a601557b9d157ef72.jsonl` | 7 | 234,663 | 8,928 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a90c6ca451d9c7d61.jsonl` | 32 | 2,677,121 | 18,010 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a9a7406a42a9cc919.jsonl` | 2 | 35,395 | 8,954 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-aa7026486b36f4544.jsonl` | 25 | 1,842,094 | 12,989 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed.jsonl` | 318 | 62,573,699 | 272,634 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-a8d5a659aa2dcf40a.jsonl` | 5 | 215,450 | 11,090 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8.jsonl` | 1,473 | 582,501,356 | 2,138,768 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8/subagents/agent-ae6d8a4a5050d9878.jsonl` | 17 | 852,748 | 50,884 |
