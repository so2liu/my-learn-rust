# 忘记 await — 协程静默丢失

## Python 的问题

```python
user = fetch_user(1)       # 忘了 await
user = await fetch_user(1) # 正确写法
```

在 Python 中，`async def` 函数被调用时不会执行函数体，而是返回一个 **协程对象（coroutine）**。如果你忘了 `await`，你拿到的是协程对象本身，而不是函数的返回值。

这个 bug 之所以隐蔽，是因为：

1. **不会立即报错** —— 协程对象是一个合法的 Python 对象
2. **布尔判断为 True** —— `if user:` 会通过，因为协程对象是 truthy
3. **只有 RuntimeWarning** —— Python 3.12+ 会在 GC 回收时发出 `"coroutine was never awaited"` 警告，但这是运行时警告，不是错误
4. **日志很容易淹没** —— 在生产环境的大量日志中，这条警告常常被忽略

真实事故场景：忘了 `await` 写入数据库的操作，导致数据静默丢失，直到用户投诉才发现。

## Rust 如何防住

Rust 的 `async fn` 同样返回一个 `Future` 而不是立即执行。但有两层保护：

### 保护层 1: 类型系统

```rust
let user = fetch_user(1);        // 类型: impl Future<Output = HashMap<...>>
let user = fetch_user(1).await;  // 类型: HashMap<String, String>
```

如果你忘了 `.await`，`user` 的类型是 `Future`，不是 `HashMap`。后续任何试图把它当 `HashMap` 用的操作（`user["name"]`）都会触发**编译错误**。类型不匹配，无法含糊过去。

### 保护层 2: `#[must_use]`

Rust 的 `Future` trait 标记了 `#[must_use]`。即使你完全不使用返回值：

```rust
fetch_user(1);  // warning: unused implementer of `Future` that must be used
```

编译器会发出警告。如果你的项目开启了 `#[deny(unused_must_use)]`（很多团队会这么做），这个警告直接升级为编译错误。

### 对比

| | Python | Rust |
|---|--------|------|
| 忘了 await 的后果 | 运行时静默失败 | 编译错误 / 编译警告 |
| 检测时机 | GC 回收时的 RuntimeWarning | 写代码时，编辑器立刻红线 |
| 类型检查 | mypy 可能能发现（如果你用了的话） | 编译器强制检查，无法跳过 |

## 运行方式

```bash
# Python 版本 — 注意观察 RuntimeWarning
python problem.py

# Rust 版本
cd solution && cargo run
```
