# async 任务间共享可变状态 — TOCTOU 竞态

## Python 的问题

这是最隐蔽的一类并发 bug：**TOCTOU（Time-of-check to Time-of-use）竞态**。

```python
# Step 1: 检查库存
current = inventory[item]
if current < quantity:
    return

await asyncio.sleep(0.01)  # ← 切换点！

# Step 2: 扣减库存 — 用的是过时的 current 值
inventory[item] = current - quantity
```

即使 Python asyncio 是单线程的，`await` 也是一个**协程切换点**。在 Step 1 和 Step 2 之间，其他协程可能已经把库存扣光了。但你的代码还在用 Step 1 时读到的旧值来操作。

运行 `problem.py`，你会看到：
- 10 个订单全部"成功"（每个买 3 个）
- 库存从 10 变成 **-17**
- 这在逻辑上不可能，但 Python 不阻止你

这类 bug 的特点：
1. **单步调试永远正确** —— 因为只有一个协程在执行
2. **低并发时正常** —— 切换概率低
3. **高并发时偶发** —— 极难稳定复现
4. **没有异常** —— 不会抛错，只是数据悄悄变成不合法的状态

## Rust 如何防住

在 Rust 中，你无法直接在两个 async task 里同时持有 `&mut HashMap`。编译器会报错。

要共享可变状态，你**必须**使用 `Arc<Mutex<T>>`（或 `Arc<RwLock<T>>`），这就逼迫你在写代码时就思考一个关键问题：**锁的粒度应该多大？**

### 解法的核心

```rust
async fn process_order(...) {
    // lock() 的范围覆盖了"检查 + 扣减"整个操作
    let mut inv = inventory.lock().await;

    let current = *inv.get(item).unwrap_or(&0);
    if current < quantity {
        return; // 锁在这里自动释放（MutexGuard drop）
    }

    inv.insert(item.to_string(), current - quantity);
    // 锁在函数返回时自动释放
}
```

通过把"检查库存"和"扣减库存"放在**同一个锁区间**内，TOCTOU 竞态在结构上被消除了。没有其他协程能在你检查和操作之间插入。

### Rust 的设计哲学

Rust 不是通过"更好的锁"来解决问题的。它的核心思路是：

> **如果你想在并发环境中修改共享数据，你必须在类型层面告诉编译器你打算怎么做。**

- 不加锁？编译失败 —— 因为两个 task 不能同时持有 `&mut T`
- 加了锁？锁的范围在代码中一目了然 —— `MutexGuard` 的生命周期就是锁的范围
- 忘记释放锁？不会发生 —— `MutexGuard` 实现了 `Drop`，离开作用域自动释放

### 对比

| | Python asyncio | Rust tokio |
|---|----------------|------------|
| 共享状态 | 直接读写全局变量，无需任何标记 | 必须 `Arc<Mutex<T>>`，意图显式 |
| 竞态检测 | 无（需要开发者自行意识到 `await` 是切换点） | 编译器强制你处理并发访问 |
| TOCTOU | 常见且难调试 | 锁粒度清晰可控，结构性消除 |
| 锁释放 | 手动 `lock.release()` 或 `async with` | `Drop` 自动释放，不会忘 |

## 运行方式

```bash
# Python 版本 — 观察库存变成负数
python problem.py

# Rust 版本 — 库存永远 >= 0
cd solution && cargo run
```

## 延伸思考

示例中在锁内做了 `sleep`（模拟 I/O），这在实际项目中是不推荐的——会导致其他 task 长时间等锁。更好的做法是：

1. 在锁内只做"检查 + 标记已预留"
2. 释放锁
3. 做 I/O
4. 再拿锁，完成最终的扣减

但重点是：在 Rust 中，**你必须主动思考这个问题**，因为编译器不让你回避。而在 Python 中，你可以写出"看起来正确"的代码，直到线上出事。
