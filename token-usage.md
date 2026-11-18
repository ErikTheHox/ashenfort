# Token usage

Counted 2026-11-18 11:10 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-15T11:26:35.790Z to 2026-11-18T11:10:31.762Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 5,529 |
| Input, uncached | 11,860 |
| Input, written to cache | 17,585,036 |
| Input, read from cache | 2,315,407,896 |
| **Input, all** | **2,333,004,792** |
| **Output** (including thinking) | **6,440,819** |
| of which thinking | 2,673,436 |
| **Input + output** | **2,339,445,611** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-15 | 619 | 347,290,628 | 1,464,252 |
| 2026-11-16 | 1,676 | 640,583,110 | 1,698,054 |
| 2026-11-17 | 2,017 | 847,303,628 | 2,005,836 |
| 2026-11-18 | 1,217 | 497,827,426 | 1,272,677 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 5,529 | 2,333,004,792 | 6,440,819 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-fable-5-2 | 496 | 221,813,667 | 1,234,473 |
| claude-haiku-5-5 | 14 | 485,508 | 28,972 |
| claude-opus-5-5 | 5,019 | 2,110,705,617 | 5,177,374 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/531b34f1-6237-4ae7-a79e-4f5223fb7053.jsonl` | 633 | 282,443,459 | 759,104 |
| `-home-claude-dev/531b34f1-6237-4ae7-a79e-4f5223fb7053/subagents/agent-a12be5f1b04483e6a.jsonl` | 50 | 5,670,970 | 22,876 |
| `-home-claude-dev/531b34f1-6237-4ae7-a79e-4f5223fb7053/subagents/agent-a646f7c03c7fb7323.jsonl` | 61 | 9,208,741 | 35,858 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6.jsonl` | 1,442 | 737,332,136 | 1,578,945 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a2b7bc897f2c44ac1.jsonl` | 24 | 4,334,417 | 28,929 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a2c3cfdcf4334d056.jsonl` | 19 | 1,279,105 | 9,367 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a4bcd01d799927ec4.jsonl` | 39 | 2,150,551 | 16,751 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a52461df67aa98706.jsonl` | 32 | 4,433,555 | 33,611 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a601557b9d157ef72.jsonl` | 7 | 234,663 | 8,928 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a90c6ca451d9c7d61.jsonl` | 32 | 2,677,121 | 18,010 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a9a7406a42a9cc919.jsonl` | 2 | 35,395 | 8,954 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-aa7026486b36f4544.jsonl` | 25 | 1,842,094 | 12,989 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed.jsonl` | 1,391 | 620,457,263 | 1,323,964 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-a601b8293fc6c9d15.jsonl` | 40 | 5,119,352 | 59,435 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-a8d5a659aa2dcf40a.jsonl` | 5 | 215,450 | 11,090 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-ac3499402ce48ac95.jsonl` | 175 | 60,268,221 | 251,132 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-ad20866ea6b13e1c3.jsonl` | 62 | 11,948,195 | 71,224 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8.jsonl` | 1,473 | 582,501,356 | 2,138,768 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8/subagents/agent-ae6d8a4a5050d9878.jsonl` | 17 | 852,748 | 50,884 |
