# Token usage

Counted 2026-11-22 00:28 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T23:55:21.659Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 2,894 |
| Input, uncached | 6,014 |
| Input, written to cache | 6,979,484 |
| Input, read from cache | 1,115,512,858 |
| **Input, all** | **1,122,498,356** |
| **Output** (including thinking) | **2,044,684** |
| of which thinking | 731,175 |
| **Input + output** | **1,124,543,040** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 492 | 144,614,854 | 304,389 |
| 2026-11-21 | 1,011 | 272,896,587 | 575,433 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 2,894 | 1,122,498,356 | 2,044,684 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 2,894 | 1,122,498,356 | 2,044,684 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,981 | 896,245,950 | 1,530,552 |
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 913 | 226,252,406 | 514,132 |
