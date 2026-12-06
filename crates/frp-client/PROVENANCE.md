# frp-client（第三方 vendor 目录）

这个目录不是本项目原创代码，是 **nfrp** 项目的 frp 客户端 crate（行为等价原版
`frpc`）。放在这里的原因见 [`docs/decisions/0007-vendor-frp-client.md`](../../docs/decisions/0007-vendor-frp-client.md)。

| 项 | 值 |
|---|---|
| 上游 | <https://github.com/Nu0vo1212/Rust-Frp> |
| 版本 | `0.7.11`（依赖 crates.io 上的 `nfrp-common 0.7.11`） |
| 许可 | Apache-2.0 |
| 为何 vendor | crates.io 上没有这个 crate（2026-12-06 查 `/api/v1/crates/frp-client` → 404），只能用路径依赖 |

## 本地改动（更新上游时唯一需要重打的两处）

1. `src/p2p.rs` 的 `supported_verify_schemes` 加 `#[allow(deprecated)]`：上游按旧
   rustls 0.23 API 调 `ring::default_provider()`，锁定版本把该函数标了 deprecated，
   `clippy -D warnings` 会因此失败。行为不变。
2. 整个目录过了一遍 `cargo fmt`（只有 `src/lib.rs` 的模块声明行受影响），以便
   `cargo fmt --all -- --check` 通过。

除以上两处，其余内容应与上游 `0.7.11` 完全一致；不要在这个目录里做功能改动，
要改就改我们自己的调用方（`crates/ai-tool/src/agent.rs`）。

## 更新步骤

```text
1. 取上游 v0.7.x 的 frp-client 源码（能打包的 Cargo.toml 形式）
2. 整目录覆盖本目录
3. 重打上面两处补丁
4. cargo test -p frp-client && cargo clippy -p frp-client --all-targets -- -D warnings
5. Cargo.lock 里 nfrp-common 的版本要跟着变
```
