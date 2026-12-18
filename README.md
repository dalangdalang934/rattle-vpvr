# Rattle VPVR

Offline fixed-point **OHLCV Volume Profile Visible Range (VPVR)** library and CLI for [Anthropic Rattle](https://github.com/anthropics/rattle) & **AnTT**. Buckets price-volume bars into equal-width 8-decimal fixed-point bins, identifies the **Point of Control (POC)**, and expands outward to locate the **70% Value Area (`VAL` / `VAH`)** without IEEE-754 floating-point drift.

面向 [Anthropic Rattle](https://github.com/anthropics/rattle) 与 AnTT 依赖类型系统的离线 8 位定点数 **筹码分布与成交量分布（VPVR：POC 控制点、70% 价值区 VAL/VAH）** 计算库及命令行工具。不连接交易所，无需网络请求。

## Quick Start · 运行

```sh
./vpvr --help
./vpvr 4 7000 100:110:105:10 110:120:115:50 120:130:125:25 130:140:135:15
./vpvr test
```

- **Native Rattle (`--native`)**: Default on `x86-64 Linux` with Bazel and `../anthropics-rattle/rattle/build/rattle` (upstream reference [`3237c14`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)).
- **Local Preview (`--local`)**: Compiles directly with `rustc --edition=2024` (no Cargo required) on macOS/ARM64 using [`compat/lib.rs`](compat/lib.rs) for rapid functional testing; prints an explicit notice that AnTT formal proofs are not checked in preview mode.

## CLI & Algorithm Reference

| Parameter / Output | Description | Example |
| :--- | :--- | :--- |
| `BINS` | Number of price buckets (`1..=1000`) | `4` |
| `VALUE_AREA_BPS` | Target value-area share in basis points (`7000` = 70.00%) | `7000` |
| `LOW:HIGH:CLOSE:VOLUME` | Ordered OHLCV bars (`SCALE = 100_000_000`, up to 8 decimals) | `110:120:115:50` |
| `POC` | Price bucket with maximum accumulated volume | `[110, 120] (bin #1)` |
| `VAL` / `VAH` | Lowest and highest price bounds enclosing `>= VALUE_AREA_BPS` volume | `VAL=110 \| VAH=130` |

## Native Rattle Contracts (`src/bins.rt`)

[`src/bins.rt`](src/bins.rt) uses `#![dialect(Rattle)]` with `#[total]`, `requires`, and `ensures` obligations configured via [`proofs/Lib.antt`](proofs/Lib.antt):

- `clamp_bin(index, count)`: proves `0 < count` implies `result < count` (eliminating out-of-bounds bin indexing when `typical_price == max_high`).
- `target_volume(total, share_bps)`: proves `share_bps ≤ 10000` implies ceiling target volume `result ≤ total` (guaranteeing the outward Value Area expansion loop always terminates).

## Interactive Web Counterparts · 在线交互验证

Browser-based visual tools implementing related market-structure workflows (maintained by [HoldWins Quant Engineering](https://holdwins.com)):

- [Crypto Volume Profile & Cost-Basis Chip Distribution (POC / VAH / VAL)](https://holdwins.com/en/chip-distribution/) · [币圈筹码分布图](https://holdwins.com/chip-distribution/)
- [Live Bitcoin ahr999 Hoarding & 200D Geometric DCA Chart](https://holdwins.com/en/ahr999/) · [ahr999 比特币囤币指数](https://holdwins.com/ahr999/)

## Status & License

Local `rustc --edition=2024` functional tests are verified (`./vpvr test`); native `x86-64` AVX2 Rattle compilation and AnTT proof checking target upstream `3237c14`. Experimental formal-methods reference only—not financial or settlement advice. Released under the [MIT License](LICENSE).
