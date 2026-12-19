# rmk_naginata

RMK (Rust Mechanical Keyboard) v0.9 + 薙刀式 v18（同時打鍵かな入力・編集モード・OS切替対応）ファームウェア実装（Raspberry Pi Pico / RP2040 用）。

ハードウェア構成・キーマップは `eswai/kmk_naginata` の `examples/Raspberry_Pi_Pico/code.py`（4×10 / COL2ROW）に準拠しています。Vial は無効化しています。

## 構成

- `naginata-core/`: `no_std` 純粋 Rust の薙刀式 v18 エンジン（232 エントリ辞書・3 キー同時打鍵バッファ・`min_overlap_ms` ロールオーバー分離・連続シフト・編集モード・Win/Mac/Linux 切替）
- `firmware/`: RP2040 用 RMK ファームウェア本体（USB HID、`Action::User` + `USB_REPORT_CHANNEL` 統合）
- `scripts/elf2uf2.py`: RP2040 ELF → UF2 変換スクリプト
- `docs/design.md`: アーキテクチャ・詳細設計文書

## テスト（PC上）

```bash
cargo test -p naginata-core
```

## ビルド & UF2 生成

`rustup` の `thumbv6m-none-eabi` ターゲットがインストールされたツールチェーンで実行します。

```bash
cargo build --release -p rmk-naginata-pico --target thumbv6m-none-eabi
python3 scripts/elf2uf2.py \
  target/thumbv6m-none-eabi/release/rmk-naginata-pico \
  target/rmk-naginata-pico.uf2
```

生成された `target/rmk-naginata-pico.uf2` を、BOOTSEL ボタンを押しながら接続した Raspberry Pi Pico (`RPI-RP2` ドライブ) へコピーしてください。

## 操作概要

- **薙刀式 ON / OFF**: 専用キー（右下2キー）、または Layer 0 での `H+J`（ON）/ `F+G`（OFF）。薙刀式レイヤー上でも `H+J` / `F+G` が動作します。
- **OS 切替**: `LOWER + RAISE`（ADJUST レイヤー）の上段右側
  - `Y` 位置: Windows (`NGSW_WIN`)
  - `U` 位置: macOS (`NGSW_MAC`, デフォルト)
  - `I` 位置: Linux (`NGSW_LNX`)
  - `O` 位置: 現在の OS 名を出力 (`NG_SHOS`)
- **ブートローダ起動**: `LOWER + RAISE` + 左上（`Q` 位置）

## ライセンス

このリポジトリのコードは、以下のいずれかのライセンスの下で提供されます（`MIT OR Apache-2.0`）。

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

### クレジット

- 「薙刀式」は大岡俊彦氏が考案した日本語かな入力配列です。本リポジトリのライセンスは実装コードを対象としています。
- ファームウェア基盤には [RMK](https://github.com/rmk-rs/rmk) を使用しています。

