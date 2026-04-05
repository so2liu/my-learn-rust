# async 超时后任务仍在运行

## Python 的问题

Python 的 `asyncio.wait_for(coro, timeout)` 在超时时调用 `task.cancel()` 发送 `CancelledError`。但如果任务捕获了这个异常，它可以**继续运行并产生副作用**：

```python
async def process_order(order_id):
    try:
        await step_1()  # 执行了
        await step_2()  # 在这里超时，收到 CancelledError
        await step_3()
    except asyncio.CancelledError:
        # ❌ 捕获取消，继续执行副作用
        database["status"] = "partially_processed"
        # 没有重新抛出！

# 调用者以为操作已停止，实际上数据库被修改了
result = await asyncio.wait_for(process_order("1001"), timeout=1.0)
```

真实案例：支付服务设置了 5 秒超时，超时后向用户显示"支付失败"。但任务捕获了取消异常继续执行扣款逻辑，导致用户被扣款但看到的是"失败"。

## Rust 如何解决

`tokio::time::timeout` 超时后直接 **drop 内部的 Future**，Future 在下一个 `.await` 点停止执行：

```rust
match timeout(Duration::from_secs(1), process_order(db)).await {
    Ok(result) => println!("成功: {result}"),
    Err(_) => {
        // Future 已被 drop，不会继续执行新代码
    }
}
```

### Rust 超时保证的

1. **Future 停止执行** -- 在下一个 `.await` 点不再被 poll
2. **不会产生新副作用** -- 被 drop 的 Future 不可能"复活"继续运行
3. **资源自动清理** -- Future 持有的资源通过 Drop trait 释放

### Rust 超时不保证的

1. **不撤销已执行的副作用** -- 已写入的数据不会自动回滚
2. **同步代码可能延迟停止** -- 取消只在 `.await` 点生效
3. **子任务不自动取消** -- `tokio::spawn` 创建的子任务需要手动 `abort()`

对于需要事务语义的场景，仍然需要显式的事务/回滚逻辑。但核心优势是：**被 drop 的 Future 不可能继续执行新代码**。

## 对比

| | Python | Rust |
|---|--------|------|
| 超时机制 | `asyncio.wait_for(timeout=)` | `tokio::time::timeout` |
| 超时后行为 | 发送 `CancelledError`，可被捕获 | drop Future，在 `.await` 点停止 |
| 能否拒绝超时 | 可以（捕获异常） | 不可以（drop 不可阻止） |
| 已执行的副作用 | 可能被扩大（任务继续运行） | 不会扩大（Future 停止执行） |
| 资源清理 | 手动 `finally` / `async with` | Drop trait 自动清理 |
| 事务回滚 | 需手动实现 | 也需手动实现（Drop 不撤销副作用） |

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
