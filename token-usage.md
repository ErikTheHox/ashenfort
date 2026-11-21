# Token usage

Counted 2026-11-21 22:54 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T22:54:31.646Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 2,721 |
| Input, uncached | 5,648 |
| Input, written to cache | 6,734,562 |
| Input, read from cache | 1,036,817,124 |
| **Input, all** | **1,043,557,334** |
| **Output** (including thinking) | **1,915,647** |
| of which thinking | 675,639 |
| **Input + output** | **1,045,472,981** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 492 | 144,614,854 | 304,389 |
| 2026-11-21 | 838 | 193,955,565 | 446,396 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 2,721 | 1,043,557,334 | 1,915,647 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 2,721 | 1,043,557,334 | 1,915,647 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,886 | 847,659,512 | 1,442,100 |
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 835 | 195,897,822 | 473,547 |
