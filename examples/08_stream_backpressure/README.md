# async Stream 没有背压

## Python 的问题

在 Python 中，当生产者和消费者通过队列解耦时，默认没有背压保护：

```python
queue = asyncio.Queue()  # ❌ 无界！默认 maxsize=0 表示无限
```

如果生产者速度远快于消费者：
1. 数据在队列中无限堆积
2. 内存持续增长
3. 最终 OOM 崩溃
4. **没有任何警告或编译期提示**

虽然 Python 提供了 `asyncio.Queue(maxsize=N)` 来实现背压，但这需要开发者**主动选择**。默认行为是无界的——这是一个危险的默认值。

### async generator 的假背压

async generator 看起来有背压（一个一个 yield），但一旦你引入 Queue 或多个并发生产者，这种"背压"就消失了：

```python
async def producer():
    async for item in fast_source():
        await queue.put(item)  # 无界队列，put 永远不等待
```

## Rust 的解决方案

在 Rust/tokio 中，**有界 channel 是默认 API**：

```rust
// 必须指定容量 — 编译器强制你思考背压
let (tx, rx) = mpsc::channel::<i32>(3);

// 当 channel 满了，send 自动等待
tx.send(item).await.unwrap();
```

### 关键设计哲学差异

Rust 的 `mpsc::channel(bound)` 要求你显式指定容量。当 channel 满了，`send().await` 会自动暂停生产者，等消费者取走数据后才继续。这就是**背压**：消费者的处理速度自然地控制了生产者的发送速度。

如果你真的需要无界 channel，必须主动选择：

```rust
// ⚠️ 需要主动选择无界版本
let (tx, rx) = mpsc::unbounded_channel::<i32>();
```

这和 Python 正好**反过来**：
- Python: 无界是默认的，有界需要主动选择
- Rust: 有界是默认的（也是唯一的 `channel` API），无界需要主动选择

### 内存安全保证

有界 channel 提供了内存使用的上限保证：

```
内存使用上限 = channel 容量 x 单个消息大小
```

无论生产者多快，channel 最多只占用固定大小的内存。

## 对比

| | Python | Rust |
|---|--------|------|
| 默认队列/channel | 无界（`Queue()`） | 有界（`channel(N)`） |
| 背压 | 需要主动选择 `maxsize=N` | 默认内置 |
| 无界版本 | 默认行为 | 需要主动选择 `unbounded_channel()` |
| 队列满时 | 无界队列永远不满 | `send().await` 自动等待 |
| 内存保护 | 无上限 | 容量 x 消息大小 |
| 设计哲学 | 方便优先 | 安全优先 |

## 运行

Python:
```bash
python problem.py
```

Rust:
```bash
cd solution
cargo run
```

观察有界 channel 的输出：生产者发送 3 个 item 后就会暂停，等消费者处理完才继续发送。而无界版本中，生产者会瞬间发完所有数据。
