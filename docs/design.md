# 設計文書: rmk_naginata (RMK v0.9 + 薙刀式 v18 / RP2040)

## 1. 概要・目的

Rust 製キーボードファームウェア [RMK](https://github.com/rmk-rs/rmk) (v0.9) 上で、QMK/KMK 薙刀式 v18 と同等の日本語かな入力（同時打鍵・連続シフト・編集モード・OS 切替）を、ホスト側の常駐ソフトなしでキーボード単体完結で実現する。

### ターゲット仕様
* **MCU / 接続**: Raspberry Pi Pico (RP2040) / USB 接続のみ（BLE・Vial は無効）
* **ハードウェア基準**: `eswai/kmk_naginata` の `examples/Raspberry_Pi_Pico/code.py`
  * マトリクス: 4 行 × 10 列（40 キー）、`COL2ROW`
  * Row (Input, Pull-Down): `GP7, GP8, GP9, GP10`
  * Col (Output): `GP15, GP14, GP13, GP12, GP11, GP20, GP19, GP18, GP17, GP16`
* **配列**: 薙刀式 v18 トップ版（232 エントリ）
* **対象 OS**: macOS（デフォルト）/ Windows / Linux（実行時切替）

---

## 2. 全体アーキテクチャ

RMK は QMK のような同期フック（`process_record_user`）ではなく、Embassy ベースの非同期イベント駆動アーキテクチャを採用している。そのため、**「純粋 Rust の薙刀式エンジン (`naginata-core`)」** と **「RMK 統合層 (`firmware`)」** の 2 クレート構成に分離する。

```text
[物理キー / Matrix (4x10 COL2ROW)]
        │
        ▼
[RMK Keyboard タスク]
  ・デバウンス / レイヤー解決 / コンボ (H+J, F+G) / トライレイヤー
  ・Action::User(id) は RMK 側で HID レポートを出さない
        │
        │ ActionEvent / ModifierEvent (Pub/Sub)
        ▼
┌──────────────────────────────────────────────────────────┐
│ firmware/src/naginata_proc.rs (NaginataProcessor)        │
│  ・Ctrl/Alt/Gui 併用時は QWERTY キーとしてスルー          │
│  ・NGON/NGOFF とレイヤー切替の連動                        │
│  ・OS 切替 (Win / Mac / Linux) と OS 名出力               │
│  ・OutputOp を USB_REPORT_CHANNEL へ順次送出              │
└───────────────────────────┬──────────────────────────────┘
                            │ press_key / release_key / tick (now_ms)
                            ▼
┌──────────────────────────────────────────────────────────┐
│ naginata-core (no_std / heapless)                        │
│  ・dict_v18.rs  : 薙刀式 v18 辞書 (232 エントリ, const)   │
│  ・engine.rs    : 3 キーバッファ・ラップ判定・連続シフト   │
│  ・edit_mode.rs : 編集モード・OS 別ショートカット/Unicode  │
│  ・keycode.rs   : NgKey / HidKey / OsMode / OutputOp     │
└──────────────────────────────────────────────────────────┘
```

### クレート分離の利点
1. **PC 上での高速テスト**: `naginata-core` はマイコン非依存（`#![cfg_attr(not(test), no_std)]`）のため、`cargo test -p naginata-core` で同時打鍵・ロールオーバー・連続シフト・編集モード・OS 切替を検証できる。
2. **RMK 本体への低結合**: RMK v0.9 本体を改変せず、標準公開 API（`Action::User`, `ActionEvent`, `ModifierEvent`, `USB_REPORT_CHANNEL`）のみで統合している。
3. **HID レポート競合の回避**: USB 単体構成の RMK では `Action::User(id)` が HID レポートを送出しないため、薙刀式キー押下中に RMK の `Keyboard` タスクと `NaginataProcessor` が競合しない。

---

## 3. クレート・ファイル構成

```text
rmk_naginata/
├── Cargo.toml                  # ワークスペース定義 (Embassy patch 同期)
├── docs/
│   └── design.md               # 本設計文書
├── naginata-core/              # 純粋 Rust (no_std) 薙刀式 v18 エンジン
│   ├── src/
│   │   ├── lib.rs              # 公開エクスポート
│   │   ├── keycode.rs          # NgKey(0..31), HidKey, OsMode, OutputOp
│   │   ├── dict_v18.rs         # v18 辞書 232 エントリ (ShiftKind, NgAction)
│   │   ├── engine.rs           # NaginataEngine (状態機械・バッファ・タイマー)
│   │   └── edit_mode.rs        # 編集モード・マクロ・OS 別 Unicode 出力
│   └── tests/
│       └── naginata_v18.rs     # 単体テストスイート (8 テスト)
├── firmware/                   # RP2040 ファームウェア (RMK v0.9)
│   ├── build.rs                # memory.x コピー・リンカフラグ
│   ├── memory.x                # RP2040 Flash/RAM 配置
│   └── src/
│       ├── main.rs             # ピン設定・コンボ・トライレイヤー・タスク起動
│       ├── keymap.rs           # 4x10 × 5 レイヤー定義・User ID 割当
│       └── naginata_proc.rs    # RMK 非同期統合・HID 送出・ショートカットスルー
└── scripts/
    └── elf2uf2.py              # RP2040 ELF -> UF2 変換スクリプト
```

---

## 4. キーマップ・レイヤー設計

| レイヤー | 名称 | 用途 |
|---|---|---|
| Layer 0 | QWERTY | ベース英数配列。コンボ `H+J` → `df!(1)` (NGON)、`F+G` → `df!(0)` (NGOFF) |
| Layer 1 | 薙刀式 v18 | 30 文字キー (`NGQ`..`NGSLSH`) + `NGSFT` (Space 側) + `NGSFT2` (Enter 側) |
| Layer 2 | LOWER | 記号・数字 (`MO(2)`) |
| Layer 3 | RAISE | 記号・カーソル (`MO(3)`) |
| Layer 4 | ADJUST | トライレイヤー (`LOWER + RAISE`)。F1–F12、OS 切替、`NG_SHOS`、Bootloader |

### `Action::User(id)` 割り当て

| ID 範囲 | 用途 |
|---|---|
| `0..=29` | `NgKey::Q`..`NgKey::Slsh`（薙刀式ビット `0..29`） |
| `30` | `NgKey::Sft`（センターシフト / 単打: Space） |
| `31` | `NgKey::Sft2`（センターシフト / 単打: Enter） |
| `32` | `USER_NGSW_WIN`（Windows モードへ切替） |
| `33` | `USER_NGSW_MAC`（macOS モードへ切替） |
| `34` | `USER_NGSW_LNX`（Linux モードへ切替） |
| `35` | `USER_NG_SHOS`（現在 OS 名を `"win"` / `"mac"` / `"linux"` としてタイプ） |

---

## 5. `naginata-core` 詳細設計

### 5.1 辞書構造 (`dict_v18.rs`)
* 全 232 エントリを Flash 上の `const DIC: &[DicEntry]` に配置（ヒープ割り当てなし）。
* 各エントリは `shift: ShiftKind`、`douji: u32`（ビットマスク）、`action: NgAction` を持つ。
* `ShiftKind`（6 種）:
  * `None`: 単打・同時押し
  * `Shft`: センターシフト (`NGSFT` / `NGSFT2`)
  * `Df`: 編集モード（`D+F` 同時押し）
  * `Cv`: 編集モード（`C+V` 同時押し）
  * `Jk`: 編集モード（`J+K` 同時押し）
  * `Mc`: 編集モード（`M+,` 同時押し）

### 5.2 同時打鍵・ロールオーバー分離 (`engine.rs`)
* 最大 3 キーの `heapless::Vec<NgKey, 3>` をバッファとして使用。
* **先行確定と遅延フラッシュ (`min_overlap_ms = 50`)**:
  * 候補が 1 件に絞られた時点で、文字キー 2 打鍵の同時押し（かつ連続シフトでない）場合は `defer_flush = true` として 50ms 待機する。
  * 待機中に先のキーが離された場合（重なりが 50ms 未満）は、個別打鍵（例: `a` + `ka`）に分離する。
  * 50ms 以上重なった場合は `tick()`（Embassy `Timer::at(deadline)`）で同時押し（例: `ga`）として確定する。
* **連続シフト (`RENZOKU_SHIFTS`)**:
  * 2 キーシフト（`D+F`, `C+V`, `J+K`, `M+,`）→ 1 キーシフト（`Sft`, `F`, `V`, `J`, `M`）の優先順で、押下中のキーを新打鍵の前に補って完全一致する辞書エントリがあれば連続シフトとして受理する。
* **アイドルウォッチドッグ (`idle_reset_ms = 5000`)**:
  * 物理キー非押下のままバッファや状態が残った場合、5 秒経過後にフラッシュ＆クリアして復旧する。

### 5.3 編集モード・OS 別出力 (`edit_mode.rs`)
* `OutputBuf = heapless::Vec<OutputOp, 256>` に `Press` / `Release` / `Delay` / `NaginataOn` / `NaginataOff` を積む。
* **IME 切替**: macOS は `LANG1` / `LANG2`、Win/Linux は `INT4`（変換）/ `INT5`（無変換）。
* **OS 別ショートカット**: Home/End、行頭・行末選択、Cut/Copy/Paste（macOS Paste は `LGui` 前後に 100ms 遅延）、Undo/Redo、Save、カタカナ/ひらがな/再変換、EOF 等を切替。
* **Unicode 入力**:
  * Linux: `INT5` → `Ctrl+Shift+U` + hex + `Enter` → `INT4`
  * Windows: `RAlt+U` + hex + `Enter`（末尾に `Enter`）
  * macOS: `LAlt` 押下中に 4 桁 hex

---

## 6. RMK 統合・非同期実行設計 (`naginata_proc.rs`)

* `main.rs` で `embassy_futures::join::join(run_all!(matrix, storage, usb_transport, keyboard, watchdog_runner), naginata_proc.run())` により RMK コア・ストレージタスクと並列実行する。
* **OS 設定の Flash 永続化**: RMK の `storage` feature（RP2040 内蔵 2MB Flash の末尾 2 セクタ / 8KB、`StorageConfig::default()`）を有効化し、ユーザーデータスロット `0` (`USER_DATA_SLOT_OS_MODE`) を使用して `OsMode`（`Win = 0`, `Mac = 1`, `Linux = 2`）を永続化する。
  * 起動時: `NaginataProcessor::run()` のイベントループ開始前に `rmk::storage::read_user_data(0)` で読み込み、保存値があれば `switch_os()` で復元する（未保存時はデフォルト `OsMode::Mac`）。
  * 切替時: `USER_NGSW_WIN` / `USER_NGSW_MAC` / `USER_NGSW_LNX` 押下時に `rmk::storage::store_user_data(0, &[os_mode.to_u8()])` で非同期に Flash へ保存する。
* `select3` で以下の 3 イベントを待ち受ける:
  1. `ActionEvent`: `DefaultLayer(0/1)` および `Action::User(id)` を処理。
  2. `ModifierEvent`: 物理修飾キー状態 `host_mods` を追跡。
  3. `Timer::at(next_deadline_ms)`: `defer_flush` やウォッチドッグの期限発火。
* **ショートカットスルー**: `Ctrl` / `Alt` / `Gui`（`SHORTCUT_MOD_MASK = 0b1101_1101`）が押されている間は薙刀式バッファを通さず、`NgKey::passthrough_hid()` をそのまま `USB_REPORT_CHANNEL` へ送出する。
* **Layer 1 内 `F+G` による OFF**: `OutputOp::NaginataOff` 受信時（`emit_layer_switch == true` の場合のみ）、専用 `NGOFF` キー座標 `(3, 9)` の押下・解放 `KeyboardEvent` を RMK へ送出し、Layer 0 へ戻す。
* **レポート送信間隔**: 連続打鍵の順序入れ替わりや取りこぼしを防ぐため、各 `Press` / `Release` の後に `KEY_DELAY_MS = 2ms` の待機を挟む。

---

## 7. ビルド・書き込み

```bash
# 単体テスト（PC上）
cargo test -p naginata-core

# RP2040 リリースビルド
cargo build --release -p rmk-naginata-pico --target thumbv6m-none-eabi

# UF2 変換
python3 scripts/elf2uf2.py \
  target/thumbv6m-none-eabi/release/rmk-naginata-pico \
  target/rmk-naginata-pico.uf2
```

初回ビルド時の実績:
* `naginata-core` 単体テスト: 8 passed / 0 failed
* Flash 使用量: 388 blocks (99,328 bytes, 開始アドレス `0x10000000`)

---

## 8. 今後の拡張候補

* **タイミングパラメータの実機調整**: `min_overlap_ms` (現在 50ms)、`KEY_DELAY_MS` (現在 2ms)、`unicode_delay_ms` (現在 5ms) の最適化。
* **BLE / 分割キーボード対応**: BLE の接続間隔を考慮した送信キュー制御、分割時の Central 側一元処理。
