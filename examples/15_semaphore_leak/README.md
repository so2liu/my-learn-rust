# Semaphore 忘记 release

## Python 的问题

在使用 `asyncio.Semaphore` 实现连接池等资源限制时，如果使用手动 `acquire()` / `release()` 模式，异常路径中忘记 `release()` 会导致信号量许可永久泄漏，最终所有许可耗尽，新请求永远无法获取资源。

```python
await semaphore.acquire()
result = await do_work()  # ❌ 如果这里抛出异常...
semaphore.release()       # 永远不会执行！许可泄漏！
```

虽然可以使用 `async with semaphore:` 来自动释放，但 Python 不会强制你使用这个模式。

## Rust 的解决方案

`tokio::sync::Semaphore` 的 `acquire()` 方法返回一个 `SemaphorePermit` 对象，它实现了 `Drop` trait。当 `SemaphorePermit` 离开作用域时（无论是正常返回、错误返回还是 task 被取消），许可都会自动归还。

```rust
let permit = semaphore.acquire().await?;
let result = do_work().await; // 即使这里返回 Err...
// permit 在函数返回时被 drop，许可自动归还
```

这就是 RAII 模式的核心价值：资源的生命周期与变量的作用域绑定，无法忘记释放。

## 对比表

| 特性 | Python | Rust |
|------|--------|------|
| 许可释放方式 | 手动 `release()` 或 `async with` | `SemaphorePermit` 的 `Drop` 自动释放 |
| 忘记释放的可能性 | 有（不用 `async with` 时） | 无（RAII 自动管理） |
| 异常/错误时的行为 | 许可泄漏 | 许可自动归还 |
| task 取消时的行为 | 许可泄漏（除非用 `async with`） | 许可自动归还 |
| 编译器强制 | 否 | 惯用写法下由 RAII 自动管理（`mem::forget` 可绕过） |

## 运行方式

### Python（观察许可泄漏）
```bash
python problem.py
```

### Rust（观察自动归还行为）
```bash
cd solution
cargo run
```
