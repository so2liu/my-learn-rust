# 忘记释放锁

## Python 的问题

在 Python 中，`threading.Lock` 提供了 `acquire()` 和 `release()` 方法。如果开发者使用手动 acquire/release 模式，一旦在持有锁期间发生异常，`release()` 永远不会被调用，导致其他线程永远阻塞（死锁）。

虽然 Python 提供了 `with lock:` 上下文管理器来自动释放锁，但：
- 编译器/解释器不会强制你使用 `with` 语句
- `acquire()` / `release()` 仍然是合法的 API
- 在复杂的代码路径中，很容易忘记使用 `with`

```python
lock.acquire()
# 如果这里抛出异常...
do_something_risky()
lock.release()  # ❌ 永远不会执行！死锁！
```

## Rust 的解决方案

Rust 的 `std::sync::Mutex` 通过 RAII（Resource Acquisition Is Initialization）模式从根本上解决了这个问题：

- `Mutex::lock()` 返回一个 `MutexGuard` 智能指针
- `MutexGuard` 实现了 `Drop` trait，当它离开作用域时自动释放锁
- 无论是正常返回、提前 `return`、还是 `panic`，锁都一定会被释放
- Rust 没有提供手动 acquire/release 的 API，惯用写法下默认不会忘记释放（注意：`std::mem::forget` 可以绕过 Drop，但这属于非惯用用法）

```rust
{
    let guard = mutex.lock().unwrap();
    // 即使这里 panic，guard 被 drop 时锁也会自动释放
    do_something_risky();
} // guard 在这里被 drop，锁自动释放
```

当线程持有锁时 panic，Rust 会将锁标记为 "poisoned"（中毒）。其他线程尝试获取锁时会收到 `PoisonError`，可以选择恢复或传播错误。

## 对比表

| 特性 | Python | Rust |
|------|--------|------|
| 锁释放方式 | 手动 `release()` 或 `with` 语句 | `MutexGuard` 的 `Drop` 自动释放 |
| 忘记释放的可能性 | 有（不用 `with` 时） | 无（没有手动释放 API） |
| 异常/panic 时的行为 | 锁不释放（死锁） | 锁自动释放（标记为 poisoned） |
| 编译器强制 | 否 | 惯用写法下由 RAII 自动管理（`mem::forget` 可绕过） |
| 错误恢复 | 需要 try/finally | `PoisonError::into_inner()` 可恢复 |

## 运行方式

### Python（观察死锁问题）
```bash
python problem.py
```

### Rust（观察自动释放行为）
```bash
cd solution
cargo run
```
