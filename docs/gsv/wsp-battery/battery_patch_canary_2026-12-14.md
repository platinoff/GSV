# battery_v1 patch canary (2026-12-14)

**Мета:** перевірити регрес-цикл батареї на **патченій копії** моделі через
`rusty battery --compare` (identity-пак не має нічого змінити, zero-пак має змінити
вихід і впасти на гейті).

**Передумови:** MiniCPM-V-4.7-1B-Q4_K_M (оригінал не змінювався), `rusty serve :8092`,
baseline `battery_run_mt64_2026-12-14.jsonl` (7 проб, `--max-tokens 64`).
Патчені копії стаджились `rusty patch-stage` у `rusty-engine/target/wb/` і видалені після
прогону (відтворювані).

| крок | пак (sha256) | сабджект | проба | результат |
|---|---|---|---|---|
| identity | `pack_identity.wsp` (`058166ed…e844eb`) | `blk.0.ffn_down` | math-2 @64 | **pass, stop**, відповідь біт-у-біт = baseline → `compare: no regression` |
| zero | `pack_l15_attnout_zero.wsp` (`5f6b61ab…800d41`) | `blk.15.attn_output` (8192 блоки) | uk-fact-1, math-2 @64 | uk-fact-1 fail («Киев»); **math-2 pass → fail + `length`** → `compare: 2 regression(s)` ([gate], [token-limit]), exit 1 |

**Висновок:** повний WSP-цикл працює end-to-end: патч експерта → serve → батарея →
`--compare` → авто-регресія. Identity-канарейка чиста, zero-патч спіймано гейтом.
Жодного quality-claim: це лише виявлення регресій.
