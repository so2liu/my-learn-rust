# asyncio.gather 吞掉异常

## Python 的问题

`asyncio.gather` 有两种模式，都有坑：

### 默认模式：异常传播，但其他任务"泄漏"

```python
results = await asyncio.gather(task_a(), task_b(), task_c())
```

如果 `task_b` 抛异常，异常会传播到调用方。但 `task_a` 和 `task_c` **仍在后台运行**，没有被取消。它们可能继续写数据库、发消息、占资源。

### `return_exceptions=True`：异常变成值

```python
results = await asyncio.gather(*tasks, return_exceptions=True)
# results = [9.99, ValueError("已下架"), 9.99]
```

异常变成了列表中的一个元素，和正常值混在一起。`results` 的类型从 `list[float]` 悄悄变成了 `list[float | BaseException]`。如果你直接 `sum(results)`，运行时才炸。更糟的是，如果你只是遍历但没有 `isinstance` 检查，错误就被静默忽略了。

## Rust 如何防住

Rust 没有异常机制，错误通过 `Result<T, E>` 返回。当你并发执行多个任务时，每个任务的结果是 `Result<f64, String>`。

关键区别：**`Result` 是枚举类型，你必须用 `match` 处理两个分支**。

```rust
match handle.await.unwrap() {
    Ok(price) => total += price,
    Err(e) => println!("失败: {e}"),
    // 如果你删掉 Err 分支 → 编译错误：non-exhaustive patterns
}
```

编译器不允许你只处理 `Ok` 而忽略 `Err`。这不是运行时检查，不是 lint 警告，是**编译错误**。

### 更强的保证

即使你不 `match`，只是把 `Result` 放着不管：

```rust
let result = fetch_price("widget_b").await;
// warning: unused `Result` that must be used
```

`Result` 也标记了 `#[must_use]`，编译器会警告你。

| | Python `gather` | Rust 并发任务 |
|---|-----------------|--------------|
| 错误类型 | 异常混在正常值中 | `Result<T, E>` 类型分明 |
| 忽略错误 | 静默通过 | 编译错误 / 编译警告 |
| 部分失败 | 需要手动逐个 isinstance 检查 | `match` 强制处理每个分支 |
