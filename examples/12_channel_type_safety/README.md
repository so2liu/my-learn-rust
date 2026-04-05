# Channel 类型安全

## Python 的问题

Python 的 `queue.Queue` 不做任何类型检查。即使使用了类型标注 `Queue[str]`，运行时也不会阻止你放入 `int`、`dict` 等其他类型的数据。

消费者必须：
1. 对每个取出的元素做 `isinstance` 检查，代码冗长且容易遗漏
2. 用 `try-except` 包裹所有操作，只能在崩溃后补救
3. 完全信任生产者"一定"只放正确类型——祈祷式编程

```python
q: queue.Queue[str] = queue.Queue()
q.put(42)       # 没有任何警告或错误！
q.put({"a": 1}) # 照样放进去
item = q.get()
item.upper()     # AttributeError: 'int' object has no attribute 'upper'
```

## Rust 的解决方案

Rust 的 `mpsc::channel::<T>()` 是泛型的。一旦指定了类型参数 `T`，channel 就只能传输 `T` 类型的数据。尝试发送其他类型会导致**编译错误**。

如果确实需要传输多种类型的数据，必须显式定义一个 `enum`，列出所有可能的变体。消费者用 `match` 处理时，编译器会检查是否覆盖了所有变体（穷尽性检查）。

```rust
let (tx, rx) = mpsc::channel::<String>();
tx.send(42).unwrap();  // 编译错误：expected `String`, found `i32`
```

## 对比

| 特性 | Python `queue.Queue` | Rust `mpsc::channel::<T>` |
|---|---|---|
| 类型检查时机 | 无（运行时也不检查） | 编译时 |
| 放入错误类型 | 静默成功 | 编译错误 |
| 消费者处理 | 需要 isinstance / try-except | match 穷尽检查 |
| 多类型支持 | 什么都能放（无约束） | 必须定义 enum（显式声明） |
| 遗漏分支 | 运行时崩溃才发现 | 编译器警告未覆盖的变体 |

## 运行方式

Python 版本（会产生运行时错误）：
```bash
python problem.py
```

Rust 版本：
```bash
cd solution
cargo run
```
