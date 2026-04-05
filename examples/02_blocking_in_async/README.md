# 在 async 中误用阻塞调用

## Python 的问题

这是 async Python 开发者最常踩的坑：

```python
async def handle_request():
    data = requests.get("https://api.example.com")  # ❌ 阻塞！
    # 应该用: data = await aiohttp_session.get(...)
```

`requests.get` 是同步阻塞的，它会卡住整个事件循环。在它完成之前，**所有其他协程都无法执行**——即使它们只是在等 I/O。

这个坑之所以隐蔽：
1. **Python 不区分同步/异步函数的调用语法** —— 都是 `foo()`，没有任何视觉差异
2. **不报错、不警告** —— 代码"正常运行"，只是慢
3. **单请求测试时发现不了** —— 只有并发时才暴露

真实案例：一个 FastAPI 服务在 async 处理函数里调用了 `pandas.read_csv()`，单个请求 200ms 响应，但 10 个并发请求时 P99 飙到 2 秒——因为 CSV 解析阻塞了事件循环。

## Rust 如何改善

Rust **不能完全在编译期阻止**这个问题（这是诚实的），但它提供了远比 Python 强的防护：

### 1. 函数签名天然区分同步/异步

```rust
fn heavy_computation() -> String { ... }       // 同步 — 一眼看出
async fn fetch_data() -> Result<Data, Error> { ... }  // 异步
```

在 Python 中，`def` 和 `async def` 的差别只有一个关键字，而且调用时都是 `foo()`。在 Rust 中，异步函数调用必须加 `.await`，这让代码审查时更容易发现"在 async 上下文中调用了同步函数"。

### 2. `spawn_blocking` 是惯用解法

```rust
// 把阻塞操作转移到专用线程池，不卡 async 运行时
let result = tokio::task::spawn_blocking(|| {
    heavy_computation()
}).await.unwrap();
```

Python 也有 `loop.run_in_executor()`，但它用起来更啰嗦，而且很多开发者不知道。

### 3. Clippy lint

Rust 的 clippy 提供了一些 lint 来检测 async 中的阻塞调用，比如 `std::thread::sleep` 在 async 上下文中使用时会触发警告。Python 没有类似的内置 lint。

### 对比

| | Python | Rust |
|---|--------|------|
| 同步/异步函数调用语法 | 都是 `foo()`，无差别 | 异步必须 `.await`，差异显式 |
| 误用阻塞函数 | 零警告，静默变慢 | 函数签名不同 + clippy 可检测 |
| 正确处理阻塞 | `loop.run_in_executor()`（少人知道） | `spawn_blocking`（惯用且常见） |

### 诚实说明

这个例子 Rust 的优势不如前几个例子那么"硬"——不是编译错误级别的防护，而是更好的人体工程学设计。但对于日常 async 开发来说，这种"让正确的做法更自然"的设计非常有价值。
