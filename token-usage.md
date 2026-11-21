# Token usage

Counted 2026-11-21 22:12 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `carpenter-orders` folder, on every machine that has run the script,
covering 2026-11-15T11:26:35.790Z to 2026-11-21T22:09:38.680Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 12,565 |
| Input, uncached | 26,558 |
| Input, written to cache | 42,566,055 |
| Input, read from cache | 5,534,136,723 |
| **Input, all** | **5,576,729,336** |
| **Output** (including thinking) | **11,738,958** |
| of which thinking | 4,502,272 |
| **Input + output** | **5,588,468,294** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-15 | 619 | 347,290,628 | 1,464,252 |
| 2026-11-16 | 1,676 | 640,583,110 | 1,698,054 |
| 2026-11-17 | 2,076 | 852,470,313 | 2,029,783 |
| 2026-11-18 | 4,283 | 2,039,828,888 | 3,811,878 |
| 2026-11-19 | 1,687 | 891,245,358 | 1,418,638 |
| 2026-11-20 | 1,161 | 573,673,765 | 722,658 |
| 2026-11-21 | 1,063 | 231,637,274 | 593,695 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 12,565 | 5,576,729,336 | 11,738,958 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-fable-5-2 | 496 | 221,813,667 | 1,234,473 |
| claude-haiku-5-5 | 14 | 485,508 | 28,972 |
| claude-opus-5-5 | 12,055 | 5,354,430,161 | 10,475,513 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,823 | 823,034,217 | 1,411,514 |
| `-home-claude-dev/531b34f1-6237-4ae7-a79e-4f5223fb7053.jsonl` | 2,057 | 1,059,800,050 | 1,981,226 |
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
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed.jsonl` | 2,518 | 1,233,033,192 | 2,408,515 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-a601b8293fc6c9d15.jsonl` | 40 | 5,119,352 | 59,435 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-a8d5a659aa2dcf40a.jsonl` | 5 | 215,450 | 11,090 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-ac3499402ce48ac95.jsonl` | 175 | 60,268,221 | 251,132 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-ad20866ea6b13e1c3.jsonl` | 62 | 11,948,195 | 71,224 |
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 765 | 174,644,466 | 435,143 |
| `-mnt-f-dev-final-defense/0fd2d4df-c86c-4658-a47c-0611102ba313.jsonl` | 248 | 57,100,897 | 139,148 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8.jsonl` | 3,122 | 1,381,513,800 | 3,144,429 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8/subagents/agent-ae6d8a4a5050d9878.jsonl` | 17 | 852,748 | 50,884 |
