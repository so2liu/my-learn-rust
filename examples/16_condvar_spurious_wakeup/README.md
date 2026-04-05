# Condvar 虚假唤醒

## Python 的问题

条件变量（Condition Variable）在所有操作系统上都可能发生虚假唤醒（spurious wakeup）：即使没有线程调用 `notify()`，`wait()` 也可能返回。

在 Python 中，最直觉的写法是：

```python
with condition:
    condition.wait()  # ❌ 可能虚假唤醒！
    # 条件可能还不满足就继续执行了
```

正确做法需要手动加循环：

```python
with condition:
    while not data_ready:
        condition.wait()
```

或者使用 `wait_for()`（Python 3.2+）：

```python
with condition:
    condition.wait_for(lambda: data_ready)
```

但问题是：Python 不会警告你忘记检查条件，`condition.wait()` 是一个完全合法的调用。

## Rust 的解决方案

Rust 的 `std::sync::Condvar` 提供了 `wait_while` 方法，接受一个谓词闭包作为参数，内部自动处理虚假唤醒：

```rust
// 谓词返回 true 时继续等待，返回 false 时停止等待
let guard = cvar.wait_while(guard, |ready| !*ready).unwrap();
```

虽然 Rust 也提供裸 `wait()` 方法（需要手动循环），但 API 设计明确引导开发者使用带谓词的版本。此外还有 `wait_timeout_while` 支持带超时的等待。

## 对比表

| 特性 | Python | Rust |
|------|--------|------|
| 基本 API | `condition.wait()` | `cvar.wait(guard)` |
| 带谓词的 API | `condition.wait_for(predicate)` | `cvar.wait_while(guard, predicate)` |
| 带超时+谓词 | `condition.wait_for(predicate, timeout)` | `cvar.wait_timeout_while(guard, duration, predicate)` |
| 默认防虚假唤醒 | 否（需要手动循环或用 `wait_for`） | 否（但 API 设计鼓励使用 `wait_while`） |
| 谓词传递方式 | lambda 函数 | 闭包（可以直接访问 guard 内的数据） |
| 文档提醒 | 有（但容易忽略） | 有（API 设计层面引导） |

## 运行方式

### Python（观察虚假唤醒问题）
```bash
python problem.py
```

### Rust（观察 wait_while 的安全用法）
```bash
cd solution
cargo run
```
