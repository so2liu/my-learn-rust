# async 任务取消后资源泄漏

## Python 的问题

Python 的 `task.cancel()` 只是向任务发送一个 `CancelledError` 异常。问题在于：这个异常**可以被捕获并吞掉**。

```python
async def leaky_worker(conn):
    try:
        while True:
            await asyncio.sleep(1)
    except asyncio.CancelledError:
        # ❌ 吞掉了取消异常
        print("我拒绝被取消！")

    # 任务继续运行，做额外操作，连接不会被释放
    for i in range(3):
        await asyncio.sleep(0.5)
```

这导致几个严重问题：

1. **取消是"请求"而非"命令"** -- 任务可以选择忽略取消请求
2. **资源清理依赖程序员** -- 没有编译期保证资源一定会被释放
3. **没有 RAII** -- 必须手动在 `finally` 或 `async with` 中清理资源

## Rust 如何解决

在 Rust 中，取消一个 async 任务 = **drop 这个 Future**。这是不可阻止的：

```rust
struct Connection { name: String }

impl Drop for Connection {
    fn drop(&mut self) {
        // ✅ 保证执行，不可被跳过
        println!("[{}] 连接已关闭", self.name);
    }
}
```

### 两种取消方式

```rust
// 方式 1: 内联 Future — select! 自动 drop 输掉的分支
tokio::select! {
    _ = worker(conn) => { /* worker 完成 */ }
    _ = tokio::time::sleep(timeout) => { /* 超时，worker 被 drop */ }
}

// 方式 2: Spawned 任务 — 必须调用 abort()（drop JoinHandle 只是分离）
let handle = tokio::spawn(worker(conn));
handle.abort();  // 取消任务，不可被拒绝
```

### 重要注意事项

- **取消发生在 `.await` 点** -- 如果 Future 中有同步阻塞代码，取消会延迟到下一个 `.await`
- **Drop 是同步的** -- 对于需要 async 清理的资源（如 graceful protocol shutdown），仍需显式处理
- **drop JoinHandle != 取消任务** -- drop 只是分离（detach），必须用 `abort()` 取消

## 对比

| | Python | Rust |
|---|--------|------|
| 取消机制 | 发送 `CancelledError` 异常 | drop Future / abort() |
| 能否拒绝取消 | 可以，`try/except` 吞掉异常 | 不可以，drop 无法被阻止 |
| 资源清理 | 手动 `finally` / `async with` | Drop trait 自动清理基础资源 |
| 清理时机 | 不确定（依赖 GC） | 确定性的（作用域结束或 drop 时） |
| Spawned 任务 | `task.cancel()` 可被忽略 | `handle.abort()` 不可被拒绝 |

## 运行方式

Python 问题代码：

```bash
python problem.py
```

Rust 解决方案：

```bash
cd solution
cargo run
```
