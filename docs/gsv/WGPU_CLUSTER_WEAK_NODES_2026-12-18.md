# WGPU-кластер слабких вузлів — інвентар і дизайн-brief (2026-12-18)

Власник: малий лептоп + пара смартфонів. `mesh-node` і `gsv-wgpu` недоступні
(owner-gate, немає remote) — цей brief фіксує, що вже живе в доступних деревах,
що допрацьовано цією бандою і що робити після доступу. RS27-5 без рішення
власника: Serde/Hyper у стеку, Moka optional, Topcoat default UI, Rig — ідея,
Blaze blocked. Нічого з цього тут не «фліпається».

## Що знайдено (rg по доступних деревах, файли зі збігом)

| Дерево | cluster | heartbeat | wgpu | mesh | backpressure |
|---|---|---|---|---|---|
| GSV | 50 | 67 | 151 | 174 | 2 |
| poolAI | 130 | 60 | 2 | 2 | 26 |
| gsv-fruttyfly | 5 | 1 | 12 | 28 | 0 |
| llama-rs | 0 | 16 | 0 | 1 | 0 |
| rusty-engine | 4 | 17 | 2 | 2 | 0 |
| adoreble_wifi | 0 | 2 | 5 | 11 | 0 |
| telenetis | 0 | 7 | 0 | 0 | 0 |
| LinFS / rebook / ORR_DESKTOP | 1/0/0 | 0 | 0/1/0 | 0/0/1 | 0/0/1 |

`omniroute` у `~/workspace/ecosystem/` відсутній. Висновок: кластерний код
**не** живе тільки в недоступних деревах — ядро доступне:

- **GSV `src/boxes/wgpu.rs`** (~6.3k рядків) — телефонний WebGPU-mesh:
  `peer_join` (lease 60 с, durable `device_key → peer_id`), `peer_poll`
  (heartbeat = poll кожні 2 с, requeue holder-dead/stuck-claim, claim TTL
  за розміром задачі 30/300/1200 с), `task_enqueue` (shard-групи,
  route-sticky 5 с, EWMA-рейтинг, proof-gate для heavyweight, квоти
  FLOP/concurrent), `task_result` (hub-side golden-x верифікація),
  `mesh_wire`/`capability_wire` (статус), сторінка `GET /wgpu` (WGSL у
  браузері телефона). Транспорт — axum (Hyper під капотом), протокол — JSON.
- **GSV `src/boxes/grid.rs`** — durable дзеркало poolAI-флоту, профілі
  пристроїв (`cpu|gpu|server|webgpu|edge`), планувальник шарів
  (`plan_layers`: ggml-rpc lane + webgpu browser lane, 60% RAM budget,
  чесний `advice`, коли не влазить; зникнення воркера = перерахунок на
  наступному виклику). `edge.rs` — single-entry проксі до poolAI з токеном
  і rate-limit.
- **poolAI** — координатор: `network/discovery.rs` (UDP broadcast,
  register/heartbeat, timeout 15 с), `grid/` (~60 модулів: dispatch,
  envelope, locality, prefetch-backpressure, worker-health
  unhealthy-поріг, trust score, replication), `raid/` (Raft, small-world),
  job lease/epoch CAS.
- **llama-rs `llama_edge` / rusty-engine `worker.rs`** — edge-агенти:
  register → heartbeat → poll → complete, re-join на 404, lease renew.
- **gsv-fruttyfly `fruttyfly-hub`** — placement популяцій на живих
  mesh-пірах, fail-open у локальний мозок.

## Прогалини, закриті цією бандою (GSV, одна банда)

1. **Backpressure без мовчазної втрати.** Обидва enqueue-шляхи різали
   стор `tasks.drain(..keep)` при `MAX_TASKS=32` — найстаріші рядки
   викидались незалежно від статусу, тобто enqueue міг «успішно»
   знищити queued/claimed шарди попередньої групи. Тепер
   `make_queue_room` прунить тільки термінальну історію (done/failed),
   а повна живими задачами черга відхиляє enqueue явно
   (`mesh queue full …`) + audit-рядок `enqueue_queue_full`.
2. **Обмежена деградація.** Requeue не мав лічильника: отруєний шард
   крутився між телефонами вічно, група ніколи не завершувалась. Тепер
   `attempts` росте на кожному requeue, після
   `MAX_REQUEUE_ATTEMPTS=5` задача dead-letter-иться у `failed` з
   причиною; holder/claimed_ts очищаються при requeue.
3. **Serde-протокол вузлів (RS27).** `PeerPollRequest` і
   `TaskResultHead` — типізовані голови poll/result; помилки дроту ті
   самі, телеметрія (device-lost, ok/op echo) лишається lenient для
   старих сторінок телефонів.
4. **Статус.** `mesh_wire.queue {cap, live, headroom,
   max_requeue_attempts}`, `quotas_wire` публікує cap/lease/poll;
   `age_secs` saturating (clock-skew не валить wire); Topcoat pilot
   показує mesh tasks done/failed поруч з alive.

Moka тут недоречна: стор задач — малий JSONL під локом, кеш нічого не
вимірює; RS27-2 chunk-cache лишається окремим вимірюванням. Hyper
окремо не тягнемо — axum уже на ньому.

## Ідеальний кластер слабких вузлів (цільова архітектура)

- **Ролі.** Лептоп = координатор + fallback-обчислювач (ніколи не
  залежить від телефонів для інтерактиву). Телефони = опортуністичні
  WebGPU-воркери через браузер (без Termux — політика власника вже в
  коді), Pi/PC = ggml-rpc або native mesh-node, коли з'явиться доступ.
- **Discovery/heartbeat.** LAN: mDNS/UDP broadcast (poolAI) + ручний
  join за URL/QR (GSV `/wgpu`). Heartbeat = poll 2 с, lease 60 с;
  три пропуски → unhealthy (poolAI worker-health), lease-expiry →
  requeue. Ніяких довгих з'єднань, які мобільний браузер вб'є у фоні.
- **Протокол.** Serde-JSON поверх axum/Hyper, версія в envelope,
  ідемпотентні task_id, lease epoch на claim (як poolAI job CAS),
  golden-x верифікація на хабі для кожного результату — слабкий вузол
  ніколи не є джерелом правди.
- **Розподіл.** Шарди за бюджетом пам'яті (60% RAM), EWMA predicted
  latency, proof-gate перед heavyweight, sticky-route з fallback на
  будь-якого живого, 1 concurrent task/peer за замовчуванням.
- **Backpressure.** Обмежена черга з явним reject (ця банда), квота
  FLOP/task, audit кожного відхилення, headroom на статус-wire.
  Продюсер, що не вміє чекати, отримує помилку, а не тишу.
- **Деградація.** Зникнення вузла → requeue (≤5 спроб → dead-letter),
  перепланування шарів без нього, інтерактивний tier лишається на
  лептопі; повернення вузла → той самий peer_id, свіжий proof перед
  heavyweight. Жоден сценарій не блокує хаб.
- **UI.** Topcoat-статус (alive/ready, черга/headroom, done/failed,
  best peer); тонкий JS тільки в браузерному WGSL-раннері.

## Після доступу до mesh-node / gsv-wgpu (план власнику)

1. Звірити їхній протокол із `PeerPollRequest`/`TaskResultHead` і
   poolAI discovery — один envelope на весь флот, без другого діалекту.
2. Native-агент на телефоні/Pi: той самий poll/lease/attempts-контракт,
   wgpu compute напряму (без браузерного ліміту storage binding).
3. Виміряти Moka тільки там, де є повторні читання ваг/шардів
   (chunk-cache), з цифрами до/після — не «бо стандарт».
4. Тест на смартфонах: обидва телефони відкривають `GET /wgpu` у LAN,
   join → probe proof → matvec_shard група; вимкнути Wi-Fi одного
   посеред claimed — задача requeue-иться на другий, група завершується;
   повторити до dead-letter на штучно «отруєному» шарді; звірити
   `mesh_wire.queue.headroom` і Topcoat done/failed.
