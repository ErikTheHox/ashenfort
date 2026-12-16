# Token usage

Counted 2026-12-16 21:07 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `ashenfort-carts` folder, on every machine that has run the script,
covering 2026-12-06T08:49:14.760Z to 2026-12-16T21:07:55.642Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 50,042 |
| Input, uncached | 105,067 |
| Input, written to cache | 174,450,393 |
| Input, read from cache | 16,379,286,098 |
| **Input, all** | **16,553,841,558** |
| **Output** (including thinking) | **41,126,905** |
| of which thinking | 16,025,655 |
| **Input + output** | **16,594,968,463** |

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
| 2026-11-22 | 1,367 | 277,989,392 | 1,063,027 |
| 2026-11-23 | 2,177 | 587,259,262 | 1,664,775 |
| 2026-11-24 | 2,526 | 1,121,300,809 | 1,962,231 |
| 2026-11-25 | 1,136 | 477,236,405 | 766,475 |
| 2026-11-26 | 3,010 | 1,400,209,359 | 2,050,853 |
| 2026-11-27 | 1,354 | 468,096,090 | 1,019,707 |
| 2026-11-28 | 1,691 | 483,821,784 | 1,608,533 |
| 2026-11-29 | 3,070 | 957,887,781 | 3,045,585 |
| 2026-11-30 | 3,317 | 1,029,767,065 | 2,254,350 |
| 2026-12-01 | 2,019 | 510,232,779 | 1,476,620 |
| 2026-12-02 | 2,121 | 474,414,649 | 1,500,238 |
| 2026-12-03 | 1,347 | 296,613,511 | 1,584,804 |
| 2026-12-04 | 962 | 195,614,760 | 1,098,660 |
| 2026-12-05 | 2,342 | 523,284,624 | 1,861,401 |
| 2026-12-06 | 3,180 | 689,245,600 | 2,254,526 |
| 2026-12-07 | 1,741 | 356,113,826 | 1,609,859 |
| 2026-12-08 | 461 | 85,101,158 | 255,289 |
| 2026-12-09 | 207 | 39,994,976 | 120,090 |
| 2026-12-10 | 663 | 137,928,218 | 504,522 |
| 2026-12-11 | 68 | 12,521,407 | 58,691 |
| 2026-12-16 | 615 | 107,802,161 | 331,090 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| dev-1a | 645 | 136,681,810 | 427,988 |
| dev-dd | 136 | 20,038,129 | 68,204 |
| main | 48,848 | 16,304,173,355 | 40,238,378 |
| speed | 413 | 92,948,264 | 392,335 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-fable-5-2 | 8,376 | 2,807,367,394 | 9,374,788 |
| claude-haiku-5-5 | 51 | 1,351,042 | 97,332 |
| claude-opus-5-5 | 41,615 | 13,745,123,122 | 31,654,785 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/005d0de3-45d5-41da-89b0-52dacfa325c8.jsonl` | 206 | 41,876,323 | 126,640 |
| `-home-claude-dev/005d0de3-45d5-41da-89b0-52dacfa325c8/subagents/agent-aee860e624bfd01f0.jsonl` | 2 | 8,239 | 790 |
| `-home-claude-dev/009cc341-65a8-4fa8-8bba-b8beff63802a.jsonl` | 38 | 2,751,023 | 21,428 |
| `-home-claude-dev/01230e7c-5ec4-46d3-bd77-b89e631875f8.jsonl` | 99 | 11,631,406 | 41,781 |
| `-home-claude-dev/0c235133-acca-4733-b740-b0eb902f767c.jsonl` | 313 | 112,409,934 | 231,277 |
| `-home-claude-dev/10f4c9f7-df77-4789-9c33-07d1da7f6d4c.jsonl` | 124 | 17,978,187 | 74,434 |
| `-home-claude-dev/11d27aed-9070-40d1-925f-84c3d31aa009.jsonl` | 291 | 78,555,688 | 194,407 |
| `-home-claude-dev/1c73e538-0919-4cf9-923b-dc9aeb3aa43a.jsonl` | 418 | 90,753,053 | 445,097 |
| `-home-claude-dev/1c73e538-0919-4cf9-923b-dc9aeb3aa43a/subagents/agent-a34aabc021cac1c99.jsonl` | 35 | 3,297,543 | 27,488 |
| `-home-claude-dev/1c73e538-0919-4cf9-923b-dc9aeb3aa43a/subagents/agent-a65d52b8824ded0d5.jsonl` | 2 | 15,600 | 3,729 |
| `-home-claude-dev/21faafba-8f3c-495c-8111-ec9f51e64150.jsonl` | 110 | 11,720,767 | 50,529 |
| `-home-claude-dev/26336154-c30e-4c87-9631-f2c45e3f0e37.jsonl` | 623 | 137,591,782 | 418,937 |
| `-home-claude-dev/27eb941c-eabb-4fb7-be14-5a392c6485c3.jsonl` | 252 | 37,134,981 | 135,968 |
| `-home-claude-dev/2af0f295-a17d-4c0a-a4e6-ceec67fdcee5.jsonl` | 393 | 85,736,072 | 255,884 |
| `-home-claude-dev/310ed0e3-974a-477b-9d05-5b26c8b18a53.jsonl` | 66 | 17,516,178 | 72,819 |
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 2,555 | 1,057,301,485 | 2,002,150 |
| `-home-claude-dev/39372640-8c54-43c7-9f74-df837b2ada53.jsonl` | 157 | 35,326,513 | 168,797 |
| `-home-claude-dev/3ca5415d-0540-4412-b488-fb514f3bc464.jsonl` | 135 | 26,306,922 | 80,256 |
| `-home-claude-dev/4331dcca-42f6-4dc8-960c-aedf1cd9397c.jsonl` | 487 | 134,330,257 | 344,973 |
| `-home-claude-dev/51be9c10-b0c0-41ef-a599-3225e134fd5f.jsonl` | 211 | 37,568,752 | 145,291 |
| `-home-claude-dev/531b34f1-6237-4ae7-a79e-4f5223fb7053.jsonl` | 2,057 | 1,059,800,050 | 1,981,226 |
| `-home-claude-dev/531b34f1-6237-4ae7-a79e-4f5223fb7053/subagents/agent-a12be5f1b04483e6a.jsonl` | 50 | 5,670,970 | 22,876 |
| `-home-claude-dev/531b34f1-6237-4ae7-a79e-4f5223fb7053/subagents/agent-a646f7c03c7fb7323.jsonl` | 61 | 9,208,741 | 35,858 |
| `-home-claude-dev/537e0f9e-5ff7-456a-8f37-4dbfc08c7283.jsonl` | 273 | 49,614,740 | 193,583 |
| `-home-claude-dev/55301605-1b40-4e0e-b051-538c71dde6a8.jsonl` | 81 | 11,993,970 | 98,307 |
| `-home-claude-dev/55301605-1b40-4e0e-b051-538c71dde6a8/subagents/agent-ab4a2b6f81d8a5bfc.jsonl` | 3 | 30,839 | 2,533 |
| `-home-claude-dev/5641f795-e7c3-4a90-9dfc-6c62c823a57c.jsonl` | 277 | 54,929,872 | 209,769 |
| `-home-claude-dev/5665db82-3125-4b9d-989c-0a187339aedb.jsonl` | 38 | 3,064,725 | 22,467 |
| `-home-claude-dev/595179bf-25b9-4cec-984b-ce53c46c2c93.jsonl` | 138 | 16,637,237 | 71,801 |
| `-home-claude-dev/59dc2c22-2033-43e2-9dfd-983967624bbd.jsonl` | 55 | 6,642,632 | 31,424 |
| `-home-claude-dev/59f8aa7e-5d00-4676-86b3-c37aa7d1b21e.jsonl` | 293 | 62,280,333 | 257,739 |
| `-home-claude-dev/59f8aa7e-5d00-4676-86b3-c37aa7d1b21e/subagents/agent-a1b15e8f5042ee14c.jsonl` | 39 | 4,799,543 | 21,041 |
| `-home-claude-dev/59f8aa7e-5d00-4676-86b3-c37aa7d1b21e/subagents/agent-a382c0ea6562af17f.jsonl` | 52 | 6,174,569 | 28,020 |
| `-home-claude-dev/59f8aa7e-5d00-4676-86b3-c37aa7d1b21e/subagents/agent-ac2f17aec0c0b1c72.jsonl` | 25 | 2,464,677 | 20,401 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6.jsonl` | 1,442 | 737,332,136 | 1,578,945 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a2b7bc897f2c44ac1.jsonl` | 24 | 4,334,417 | 28,929 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a2c3cfdcf4334d056.jsonl` | 19 | 1,279,105 | 9,367 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a4bcd01d799927ec4.jsonl` | 39 | 2,150,551 | 16,751 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a52461df67aa98706.jsonl` | 32 | 4,433,555 | 33,611 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a601557b9d157ef72.jsonl` | 7 | 234,663 | 8,928 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a90c6ca451d9c7d61.jsonl` | 32 | 2,677,121 | 18,010 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a9a7406a42a9cc919.jsonl` | 2 | 35,395 | 8,954 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-aa7026486b36f4544.jsonl` | 25 | 1,842,094 | 12,989 |
| `-home-claude-dev/5b4e56ea-1fbf-4917-8c0a-e066409e8ee8.jsonl` | 174 | 26,938,788 | 81,406 |
| `-home-claude-dev/6c802369-0827-4d19-afdf-3c1232573d2b.jsonl` | 158 | 25,147,320 | 79,081 |
| `-home-claude-dev/70908df9-51ec-4019-9e0d-c2b27954e0df.jsonl` | 168 | 32,321,092 | 134,344 |
| `-home-claude-dev/77664e06-a551-468b-a3ed-fbc41145a29f.jsonl` | 162 | 26,916,966 | 157,253 |
| `-home-claude-dev/80e31ed9-6e94-4777-afce-6d4f0254b551.jsonl` | 228 | 41,359,811 | 166,903 |
| `-home-claude-dev/8422c049-f866-4397-a384-4cfa501ab6cd.jsonl` | 451 | 95,899,951 | 370,112 |
| `-home-claude-dev/87107f5d-7762-4da0-88c2-5c45b530b0ed.jsonl` | 210 | 43,029,086 | 186,312 |
| `-home-claude-dev/8bbc2cc5-3f10-4a8b-b19c-8f02d36c1ce4.jsonl` | 189 | 47,403,072 | 137,668 |
| `-home-claude-dev/8ccd19c1-8fb5-4f96-873c-2c6d75e078b0.jsonl` | 347 | 56,031,094 | 195,072 |
| `-home-claude-dev/8e61f820-fd11-4377-9b89-b00113405544.jsonl` | 390 | 92,953,456 | 236,601 |
| `-home-claude-dev/8e61f820-fd11-4377-9b89-b00113405544/subagents/agent-ad7047dba6e5b72bb.jsonl` | 2 | 10,785 | 2,870 |
| `-home-claude-dev/9065508d-ffbb-41fa-92b5-31a2a73dde9a.jsonl` | 488 | 115,171,556 | 314,139 |
| `-home-claude-dev/92fc7a34-95a9-4782-8f98-550c6aca3a6e.jsonl` | 397 | 90,087,543 | 419,118 |
| `-home-claude-dev/9308d898-3a94-4673-9ec2-c4534d441334.jsonl` | 390 | 88,916,860 | 507,417 |
| `-home-claude-dev/9308d898-3a94-4673-9ec2-c4534d441334/subagents/agent-a16a20a8d9e57e634.jsonl` | 3 | 45,223 | 1,866 |
| `-home-claude-dev/96847a2d-f40c-4e8d-9790-291a9a80cfcc.jsonl` | 360 | 116,144,265 | 242,262 |
| `-home-claude-dev/9d1afe05-4f23-4bbb-975a-c64a1f35e596.jsonl` | 63 | 6,244,151 | 41,292 |
| `-home-claude-dev/a28aca86-5642-4524-b086-81b9fb1d9f25.jsonl` | 1,833 | 416,655,968 | 1,741,444 |
| `-home-claude-dev/a28aca86-5642-4524-b086-81b9fb1d9f25/subagents/agent-a491788145003c668.jsonl` | 5 | 202,408 | 23,350 |
| `-home-claude-dev/a28aca86-5642-4524-b086-81b9fb1d9f25/subagents/agent-a5da4bcb9b2038205.jsonl` | 2 | 9,521 | 690 |
| `-home-claude-dev/a28aca86-5642-4524-b086-81b9fb1d9f25/subagents/agent-a8e2be9554d6853ae.jsonl` | 3 | 139,605 | 5,136 |
| `-home-claude-dev/a4b5b5cb-d043-4749-bf83-5b4eb575a7ed.jsonl` | 409 | 186,483,691 | 369,567 |
| `-home-claude-dev/a4b5b5cb-d043-4749-bf83-5b4eb575a7ed/subagents/agent-a26738e48c22a2df4.jsonl` | 108 | 16,773,386 | 53,924 |
| `-home-claude-dev/a4b5b5cb-d043-4749-bf83-5b4eb575a7ed/subagents/agent-a78213ea1c831ee61.jsonl` | 86 | 15,388,751 | 56,841 |
| `-home-claude-dev/a6c0ce89-d4b5-4626-966f-5cf4fc118866.jsonl` | 172 | 45,379,185 | 176,232 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed.jsonl` | 2,518 | 1,233,033,192 | 2,408,515 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-a601b8293fc6c9d15.jsonl` | 40 | 5,119,352 | 59,435 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-a8d5a659aa2dcf40a.jsonl` | 5 | 215,450 | 11,090 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-ac3499402ce48ac95.jsonl` | 175 | 60,268,221 | 251,132 |
| `-home-claude-dev/b1c600d5-5f62-4608-b15f-3a3d686120ed/subagents/agent-ad20866ea6b13e1c3.jsonl` | 62 | 11,948,195 | 71,224 |
| `-home-claude-dev/b8711ad1-48a6-4212-b9f9-f5487a099ab1.jsonl` | 172 | 33,948,078 | 136,458 |
| `-home-claude-dev/bcc64763-3195-4416-9d8b-31c55e0c70eb.jsonl` | 95 | 13,094,864 | 74,532 |
| `-home-claude-dev/c530e3f5-3026-457a-8033-3c68e771cb9a.jsonl` | 257 | 56,796,030 | 179,814 |
| `-home-claude-dev/c757f579-0d32-4d59-b1e5-eb208e29ba1e.jsonl` | 20 | 1,376,784 | 12,314 |
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 3,121 | 1,206,015,321 | 1,956,486 |
| `-home-claude-dev/cdbdf7e2-181c-4d60-86b8-35d44f0a889b.jsonl` | 57 | 6,355,137 | 30,110 |
| `-home-claude-dev/d45b0bd5-e4d3-4e8d-9d39-13228fa0a3ca.jsonl` | 383 | 169,085,735 | 378,630 |
| `-home-claude-dev/d5281cdd-c188-416b-9df8-cb955c623971.jsonl` | 39 | 3,824,835 | 42,636 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008.jsonl` | 1,558 | 361,332,598 | 1,287,932 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-a04dd682a23a6f824.jsonl` | 40 | 8,985,315 | 62,518 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-a066191e7a5c1e7ee.jsonl` | 32 | 4,872,405 | 43,227 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-a48912f1b6090273e.jsonl` | 52 | 10,479,503 | 49,133 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-a553482257503e3dd.jsonl` | 35 | 6,615,486 | 34,256 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-a67da67b45fcd25da.jsonl` | 41 | 7,956,105 | 63,552 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-a801c7c8071bfda89.jsonl` | 46 | 8,329,656 | 46,416 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-a8f95cf69b5309e6b.jsonl` | 39 | 2,812,888 | 18,276 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-a9fffe1b413e78ea8.jsonl` | 39 | 7,456,625 | 59,586 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-aadb5378c58c5d14a.jsonl` | 58 | 12,362,109 | 58,166 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-ab399d568bd6d1008.jsonl` | 75 | 15,541,707 | 68,436 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-abad057297f17ed5e.jsonl` | 62 | 11,576,485 | 71,234 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-ac4f2ca5821e816e0.jsonl` | 37 | 6,816,364 | 43,798 |
| `-home-claude-dev/dbbd04f4-8f10-494f-bca5-9a4adb69c008/subagents/agent-aefc7235276fe3b37.jsonl` | 42 | 8,322,455 | 44,019 |
| `-home-claude-dev/dc97f12b-ed48-421f-9e0a-c27519dee7fc.jsonl` | 273 | 51,254,586 | 158,961 |
| `-home-claude-dev/dcdce3b5-00db-4fa4-89c7-1243df689918.jsonl` | 1,643 | 693,716,979 | 1,202,372 |
| `-home-claude-dev/dcdce3b5-00db-4fa4-89c7-1243df689918/subagents/agent-ab016aa1750a353c5.jsonl` | 38 | 5,305,468 | 52,372 |
| `-home-claude-dev/df7cd6f3-40be-4b94-99fe-3f2e80fa45a2.jsonl` | 653 | 181,571,327 | 520,851 |
| `-home-claude-dev/dfc5da19-5056-487f-9b0d-b2a7c6de5574.jsonl` | 136 | 20,038,129 | 68,204 |
| `-home-claude-dev/e4f7bd95-83fd-44fe-9bef-8c1c7821fce3.jsonl` | 207 | 42,925,045 | 127,647 |
| `-home-claude-dev/e8a47373-2954-4042-a501-470a601b89c1.jsonl` | 125 | 17,337,234 | 53,704 |
| `-home-claude-dev/e9205e10-fccd-4cce-8b63-d372302f6e17.jsonl` | 499 | 221,346,733 | 391,406 |
| `-home-claude-dev/ef6dcfe5-7415-4eb3-9f60-d0683d569d1b.jsonl` | 1,757 | 863,577,521 | 1,280,065 |
| `-home-claude-dev/f561b452-1085-4f96-9bce-006d08305ddf.jsonl` | 1,089 | 349,585,755 | 597,070 |
| `-home-claude-dev/f561b452-1085-4f96-9bce-006d08305ddf/subagents/agent-a6ef1ccad32d97687.jsonl` | 3 | 136,662 | 4,430 |
| `-home-claude-dev/f561b452-1085-4f96-9bce-006d08305ddf/subagents/agent-ad42a740c57dbdc65.jsonl` | 14 | 390,046 | 8,025 |
| `-home-claude-dev/f656bfb4-31c7-4f38-b3dd-6d1728ba586e.jsonl` | 1,035 | 243,779,318 | 809,317 |
| `-home-claude-dev/f808c70e-2c2a-4801-9779-bc809002435b.jsonl` | 1,803 | 630,253,543 | 1,163,189 |
| `-home-claude-dev/f81eeb53-d847-4e8b-9c9b-c322c7d80bd8.jsonl` | 997 | 205,159,786 | 605,941 |
| `-home-claude-dev/f9aa0bd5-5542-4a6a-865a-05e950eff127.jsonl` | 348 | 168,936,866 | 481,893 |
| `-home-claude-dev/f9aa0bd5-5542-4a6a-865a-05e950eff127/subagents/agent-a515fb0176a2820d4.jsonl` | 40 | 5,874,270 | 79,965 |
| `-home-claude-dev/f9aa0bd5-5542-4a6a-865a-05e950eff127/subagents/agent-a5e012b8b8d513081.jsonl` | 33 | 4,869,627 | 21,311 |
| `-home-claude-dev/f9aa0bd5-5542-4a6a-865a-05e950eff127/subagents/agent-ab6bab2e601312f9f.jsonl` | 2 | 8,200 | 1,180 |
| `-home-claude-dev/f9aa0bd5-5542-4a6a-865a-05e950eff127/subagents/agent-af23124443f8e8d52.jsonl` | 30 | 2,018,191 | 14,249 |
| `-home-claude-dev/f9aa0bd5-5542-4a6a-865a-05e950eff127/subagents/agent-afa2852e5e7f00dd8.jsonl` | 46 | 5,090,561 | 20,231 |
| `-home-claude-dev/fca543a4-49d7-4b65-8cf9-262c31b799ee.jsonl` | 477 | 107,632,314 | 244,601 |
| `-home-claude-dev/fea375f8-0046-474c-acd2-ba2fb99beed7.jsonl` | 183 | 32,206,155 | 99,299 |
| `-mnt-c-dev-ashenfort/3223b32c-180e-4ba5-b0d3-5d7740e88871.jsonl` | 364 | 146,346,000 | 563,449 |
| `-mnt-c-dev-ashenfort/73407db9-1362-448a-855e-474c951b2e33.jsonl` | 582 | 273,188,455 | 726,810 |
| `-mnt-c-dev-ashenfort/ebb80a39-1497-4922-b83c-2a5fb3bf3eca.jsonl` | 20 | 1,537,725 | 32,217 |
| `-mnt-c-dev-final-defense/7a0d4c01-eb23-4324-bf68-20a00065a804.jsonl` | 591 | 238,244,957 | 709,060 |
| `-mnt-c-dev-final-defense/7a0d4c01-eb23-4324-bf68-20a00065a804/subagents/agent-a2d9bb1fe3b419461.jsonl` | 43 | 5,594,353 | 110,830 |
| `-mnt-c-dev-final-defense/7a0d4c01-eb23-4324-bf68-20a00065a804/subagents/agent-a655fa889fd8b581b.jsonl` | 3 | 54,169 | 6,236 |
| `-mnt-c-dev-final-defense/7a0d4c01-eb23-4324-bf68-20a00065a804/subagents/agent-a9fe1df72c81d8b51.jsonl` | 44 | 5,425,338 | 47,453 |
| `-mnt-c-dev-final-defense/7a0d4c01-eb23-4324-bf68-20a00065a804/subagents/agent-ab2ced0ccc18fb28b.jsonl` | 33 | 3,070,841 | 27,688 |
| `-mnt-c-dev-final-defense/7a0d4c01-eb23-4324-bf68-20a00065a804/subagents/agent-ab6a82e80b8b94d94.jsonl` | 4 | 131,751 | 9,150 |
| `-mnt-c-dev-final-defense/7a0d4c01-eb23-4324-bf68-20a00065a804/subagents/agent-ad1e643bfb101119e.jsonl` | 3 | 72,532 | 6,400 |
| `-mnt-c-dev-final-defense/ad3f57e4-65f0-4a6a-9a16-df58a9d6b08a.jsonl` | 45 | 5,559,150 | 58,812 |
| `-mnt-f-dev-ashenfort/094745f8-2b3f-4793-828e-27435ab7aec9.jsonl` | 870 | 183,601,511 | 747,760 |
| `-mnt-f-dev-ashenfort/25ce22bb-7edd-4994-9133-b15c35766970.jsonl` | 186 | 39,574,400 | 119,794 |
| `-mnt-f-dev-ashenfort/504c4b06-d59d-44b5-8009-296ebf12b210.jsonl` | 641 | 163,736,238 | 501,516 |
| `-mnt-f-dev-ashenfort/57aa458b-f180-4246-a096-d7c1347c60a1.jsonl` | 34 | 4,016,456 | 33,355 |
| `-mnt-f-dev-final-defense/0fd2d4df-c86c-4658-a47c-0611102ba313.jsonl` | 1,774 | 665,546,819 | 1,418,135 |
| `-mnt-f-dev-final-defense/101e170e-6781-445a-9147-8a1c2f029e44.jsonl` | 165 | 33,211,519 | 97,851 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8.jsonl` | 3,122 | 1,381,513,800 | 3,144,429 |
| `-mnt-f-dev-final-defense/52ae4a4a-ef45-4f5a-b57b-129bbe9215b8/subagents/agent-ae6d8a4a5050d9878.jsonl` | 17 | 852,748 | 50,884 |
| `-mnt-f-dev-final-defense/70b7b2c9-ea89-49f5-8429-5c834b0eb3bf.jsonl` | 391 | 154,620,851 | 289,301 |
| `-mnt-f-dev/9b66dd10-5202-48cd-a071-20e03bc34e38.jsonl` | 471 | 94,788,574 | 256,985 |
| `-mnt-f-dev/f164b801-2adb-4cc2-a63f-523a6ee12a48.jsonl` | 851 | 254,516,243 | 537,586 |
| `-mnt-f-dev/f664125f-d9fa-49d9-87a3-ca351dca2d65.jsonl` | 465 | 105,037,479 | 412,557 |
| `-mnt-f-dev/f7ac7244-d3ac-4988-85fa-8425c845dc97.jsonl` | 413 | 92,948,264 | 392,335 |
