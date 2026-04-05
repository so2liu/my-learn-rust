# select 竞争后"输家"继续运行

## Python 的问题

Python 的 `asyncio.wait(return_when=FIRST_COMPLETED)` 返回第一个完成的任务后，**其他任务仍然在后台继续运行**。

```python
tasks = {
    asyncio.create_task(call_api("api_a", 1.0, counter)),
    asyncio.create_task(call_api("api_b", 3.0, counter)),
    asyncio.create_task(call_api("api_c", 5.0, counter)),
}

done, pending = await asyncio.wait(tasks, return_when=asyncio.FIRST_COMPLETED)

winner = done.pop()
# ❌ pending 里的任务还在运行！消耗 CPU、网络、数据库连接...
# 必须手动取消:
for task in pending:
    task.cancel()
```

忘记取消不会产生任何错误或警告，泄漏的任务静默运行直到进程结束。

## Rust 如何解决

### 内联 Future: `tokio::select!`

`tokio::select!` 驱动的是内联 Future（不是 spawned 任务），某个分支完成时**自动 drop 其他分支**：

```rust
let result = tokio::select! {
    r = call_api("api_a", 500) => r,   // 如果这个先完成
    r = call_api("api_b", 1500) => r,  // ← 自动 drop，立即停止
    r = call_api("api_c", 3000) => r,  // ← 自动 drop，立即停止
};
```

这是 Rust 中"竞争多个操作取最快结果"的惯用模式。

### Spawned 任务: `tokio::spawn` + `abort()`

如果使用 `tokio::spawn`（类似 Python 的 `create_task`），drop `JoinHandle` **不会**取消任务，只是分离它。必须调用 `abort()`：

```rust
let handle = tokio::spawn(slow_task());
handle.abort();  // 取消任务，不可被拒绝
```

### 关键区别

- Python 只有一种模式（`create_task`），且取消可被拒绝
- Rust 有两种模式：内联 Future（自动清理）和 spawned 任务（需 `abort()` 但不可拒绝）

## 对比

| | Python | Rust (select!) | Rust (spawn) |
|---|--------|---------------|-------------|
| 竞争模式 | `wait(FIRST_COMPLETED)` | `tokio::select!` | `JoinSet` / `abort()` |
| 输家处理 | 继续在后台运行 | 自动 drop，立即停止 | 需调用 `abort()` |
| 忘记处理 | 静默泄漏 | 不可能忘记 | 任务会继续运行 |
| 取消可被拒绝 | 是 | 否（drop 不可阻止） | 否（abort 不可拒绝） |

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
