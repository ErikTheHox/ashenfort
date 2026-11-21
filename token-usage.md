# Token usage

Counted 2026-11-21 20:24 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-minimap` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T20:24:49.398Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,768 |
| Input, uncached | 3,672 |
| Input, written to cache | 5,392,275 |
| Input, read from cache | 799,501,962 |
| **Input, all** | **804,897,909** |
| **Output** (including thinking) | **1,381,734** |
| of which thinking | 539,037 |
| **Input + output** | **806,279,643** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 227 | 49,408,851 | 129,459 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,768 | 804,897,909 | 1,381,734 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,768 | 804,897,909 | 1,381,734 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,768 | 804,897,909 | 1,381,734 |
