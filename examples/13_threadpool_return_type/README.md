# 线程池返回值类型

## Python 的问题

Python 的 `ThreadPoolExecutor.submit()` 返回 `Future` 对象，调用 `.result()` 得到的是 `Any` 类型。即使用了类型标注 `Future[str]`，运行时也不会做任何检查。

这导致几个常见问题：
1. 不同任务返回不同类型，开发者容易搞混变量用途
2. 把 `int` 当 `str` 用、把 `str` 当 `dict` 用，只有运行时才报错
3. 不同类型的 `Future` 可以放进同一个列表，遍历时无法区分类型

```python
future_name = pool.submit(fetch_user_name, 1)   # 返回 str
future_age = pool.submit(fetch_user_age, 1)      # 返回 int

age = future_age.result()
greeting = "你好, " + age  # TypeError！运行时才发现
```

## Rust 的解决方案

Rust 的 `thread::spawn` 返回 `JoinHandle<T>`，其中 `T` 是闭包返回类型。类型信息被完整保留在类型系统中。

- `JoinHandle<String>` 的 `.join()` 返回 `Result<String, ...>`
- `JoinHandle<u32>` 的 `.join()` 返回 `Result<u32, ...>`
- 不同类型的 `JoinHandle` 不能放进同一个 `Vec`

```rust
let handle: JoinHandle<String> = thread::spawn(|| fetch_user_name(1));
let name: String = handle.join().unwrap();

// 编译错误：不能把 String 和 u32 的 JoinHandle 混在一起
let handles = vec![handle_name, handle_age]; // 类型不匹配
```

## 对比

| 特性 | Python `Future` | Rust `JoinHandle<T>` |
|---|---|---|
| 返回类型 | `Any`（无保证） | 精确的 `T` |
| 类型混用 | 运行时 TypeError | 编译错误 |
| 不同类型放入列表 | 允许（隐患） | 编译错误 |
| 字段访问安全 | 运行时检查 | 编译时检查 |
| 类型转换 | 隐式（容易出错） | 必须显式（format! 等） |

## 运行方式

Python 版本（会产生运行时 TypeError）：
```bash
python problem.py
```

Rust 版本：
```bash
cd solution
cargo run
```
