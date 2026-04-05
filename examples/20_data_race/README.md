# 数据竞争 — 多线程共享可变计数器

## Python 的问题

```python
counter += 1
```

这行看起来是一个原子操作，但实际上是三步：
1. **读** `counter` 的值到临时变量
2. **加 1**
3. **写回** `counter`

线程切换可能发生在任意两步之间。两个线程可能同时读到 `counter = 42`，各自加 1 写回 43，结果丢了一次递增。

**"但是 Python 有 GIL 啊？"** —— GIL 保证同一时刻只有一个线程执行 **字节码**，但 `counter += 1` 不是一条字节码。Python 会把它编译成 `LOAD_GLOBAL → BINARY_ADD → STORE_GLOBAL` 三条字节码，GIL 可能在任意两条之间释放。

运行 `problem.py` 几次，你会看到结果经常小于 1000000。

## Rust 如何防住

Rust 有两条核心规则（borrow checker）：

1. **同一时刻，要么有一个 `&mut T`（可变引用），要么有任意多个 `&T`（不可变引用），不能同时存在**
2. **引用的生命周期不能超过被引用对象**

当你试图在两个 `thread::spawn` 闭包里同时修改 `counter` 时，等于创建了两个 `&mut counter` —— 直接违反规则 1，编译失败。

要正确共享，你**必须**使用 `Arc<Mutex<T>>`：
- `Arc`（Atomic Reference Counting）：让多个线程共享同一个堆上的数据
- `Mutex`：保证同一时刻只有一个线程能获得锁，拿到 `&mut T`

关键区别：
| | Python | Rust |
|---|--------|------|
| 何时发现 bug | 运行时（甚至只在高并发下偶尔复现） | 编译时（代码写完就知道） |
| 修复方式 | 加 `threading.Lock()`（但没人逼你加） | `Arc<Mutex<T>>`（不加就编译不过） |
| 忘记加锁的后果 | 数据损坏、偶发 bug、线上事故 | 编译器拒绝，代码不存在 |

## 运行方式

```bash
# Python 版本 — 多运行几次看不一致的结果
python problem.py

# Rust 版本
cd solution && cargo run
```
