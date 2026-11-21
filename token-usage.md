# Token usage

Counted 2026-11-21 23:05 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T23:04:36.713Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 2,727 |
| Input, uncached | 5,660 |
| Input, written to cache | 6,737,409 |
| Input, read from cache | 1,038,878,591 |
| **Input, all** | **1,045,621,660** |
| **Output** (including thinking) | **1,918,051** |
| of which thinking | 675,639 |
| **Input + output** | **1,047,539,711** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 492 | 144,614,854 | 304,389 |
| 2026-11-21 | 844 | 196,019,891 | 448,800 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 2,727 | 1,045,621,660 | 1,918,051 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 2,727 | 1,045,621,660 | 1,918,051 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,886 | 847,659,512 | 1,442,100 |
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 841 | 197,962,148 | 475,951 |
