# Channel 关闭通知

## Python 的问题

Python 的 `queue.Queue` 没有"channel 已关闭"或"所有生产者已退出"的概念。消费者调用 `.get()` 时，如果队列为空，会永远阻塞，即使所有生产者线程都已经退出。

**注意**：Python 3.13+ 新增了 `Queue.shutdown()` 方法，可以通知消费者队列已关闭。但在 3.13 之前的版本中（仍然广泛使用），只能依赖以下 workaround：

1. **超时轮询**：`q.get(timeout=1.0)` — 超时时间难以选择，不可靠
2. **哨兵值**：每个生产者退出时发送 `None` — 需要知道生产者数量，容易出错
3. **额外标志位**：维护一个全局 `done` 标志 — 增加复杂度，有竞态条件风险

```python
# 消费者永远阻塞
item = q.get()  # ❌ 所有生产者已退出，但消费者不知道！
```

## Rust 的解决方案

Rust 的 `std::sync::mpsc` channel 内置了关闭通知机制：

- 当所有 `Sender` 被 drop 后，`Receiver::recv()` 返回 `Err(RecvError)`
- `Receiver` 实现了 `Iterator`，可以直接用 `for item in rx` 迭代，所有 Sender drop 后迭代自然终止
- `try_recv()` 可以区分 `Empty`（暂时没数据）和 `Disconnected`（channel 已关闭）

```rust
// 最优雅的写法：迭代器在所有 Sender drop 后自然终止
for item in rx {
    println!("收到: {}", item);
}
println!("所有生产者已退出");
```

不需要哨兵值、不需要超时、不需要知道生产者数量。这是通过 Rust 的所有权系统自然实现的：当所有 `Sender` 的所有者离开作用域，`Sender` 被 drop，channel 自动关闭。

**注意事项**：在多生产者模式中，如果用 `tx.clone()` 创建了多个 Sender，必须记得 `drop(tx)` 原始的 Sender，否则 channel 不会关闭。这是一个容易遗漏的步骤。

## 对比表

| 特性 | Python | Rust |
|------|--------|------|
| 关闭通知 | 无内置支持 | `Sender` drop 后自动通知 `Receiver` |
| 消费者终止方式 | timeout / 哨兵值 / 外部标志 | `recv()` 返回 `Err` 或迭代器终止 |
| 是否需要知道生产者数量 | 哨兵值方案需要 | 不需要 |
| 区分"没数据"和"已关闭" | 不支持 | `try_recv()` 区分 `Empty` 和 `Disconnected` |
| 迭代器支持 | 无 | `for item in rx { }` |
| 实现原理 | — | 所有权 + Drop trait |

## 运行方式

### Python（观察消费者阻塞/workaround）
```bash
python problem.py
```

### Rust（观察 channel 自然关闭）
```bash
cd solution
cargo run
```
