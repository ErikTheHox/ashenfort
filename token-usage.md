# Token usage

Counted 2026-11-22 22:06 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-industry-sites` folder, on every machine that has run the script,
covering 2026-11-15T11:26:35.790Z to 2026-11-22T22:01:20.680Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 15,710 |
| Input, uncached | 33,094 |
| Input, written to cache | 50,000,872 |
| Input, read from cache | 6,496,189,789 |
| **Input, all** | **6,546,223,755** |
| **Output** (including thinking) | **13,874,559** |
| of which thinking | 5,265,098 |
| **Input + output** | **6,560,098,314** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-15 | 619 | 347,290,628 | 1,464,252 |
| 2026-11-16 | 1,676 | 640,583,110 | 1,698,054 |
| 2026-11-17 | 2,076 | 852,470,313 | 2,029,783 |
| 2026-11-18 | 4,283 | 2,039,828,888 | 3,811,878 |
| 2026-11-19 | 1,875 | 924,976,511 | 1,514,768 |
| 2026-11-20 | 1,835 | 899,119,671 | 1,196,051 |
| 2026-11-21 | 2,304 | 617,136,821 | 1,320,793 |
| 2026-11-22 | 1,042 | 224,817,813 | 838,980 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 15,710 | 6,546,223,755 | 13,874,559 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-fable-5-2 | 985 | 344,186,693 | 1,703,961 |
| claude-haiku-5-5 | 14 | 485,508 | 28,972 |
| claude-opus-5-5 | 14,711 | 6,201,551,554 | 12,141,626 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 2,304 | 981,346,941 | 1,799,457 |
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
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 1,047 | 246,410,792 | 578,929 |
| `-home-claude-dev/f656bfb4-31c7-4f38-b3dd-6d1728ba586e.jsonl` | 793 | 201,110,883 | 610,466 |
| `-home-claude-dev/f808c70e-2c2a-4801-9779-bc809002435b.jsonl` | 1,272 | 438,539,802 | 771,037 |
| `-mnt-f-dev-final-defense/0fd2d4df-c86c-4658-a47c-0611102ba313.jsonl` | 565 | 156,865,581 | 361,517 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8.jsonl` | 3,122 | 1,381,513,800 | 3,144,429 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8/subagents/agent-ae6d8a4a5050d9878.jsonl` | 17 | 852,748 | 50,884 |
