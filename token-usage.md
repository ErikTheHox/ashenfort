# Token usage

Counted 2026-11-21 19:21 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T19:21:07.816Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 2,206 |
| Input, uncached | 4,582 |
| Input, written to cache | 6,159,275 |
| Input, read from cache | 903,456,716 |
| **Input, all** | **909,620,573** |
| **Output** (including thinking) | **1,632,321** |
| of which thinking | 588,102 |
| **Input + output** | **911,252,894** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 492 | 144,614,854 | 304,389 |
| 2026-11-21 | 323 | 60,018,804 | 163,070 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 2,206 | 909,620,573 | 1,632,321 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 2,206 | 909,620,573 | 1,632,321 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,586 | 761,675,205 | 1,271,613 |
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 620 | 147,945,368 | 360,708 |
