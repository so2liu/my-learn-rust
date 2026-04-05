# 全局可变状态

## Python 的问题

Python 中，任何函数都可以通过 `global` 关键字修改全局变量，没有任何保护机制：

1. **无访问控制**：任何函数随时可以 `global counter; counter = -999`，覆盖其他代码的工作
2. **可变对象更危险**：`dict`、`list` 等可变对象甚至不需要 `global` 关键字就能被任意修改
3. **无警告**：Python 不会提示你正在做危险的事情
4. **没有只读引用**：拿到对象的引用就能修改它，无法限制为"只读"

```python
config = {"debug": False, "max_retries": 3}

def modify_config():
    # dict 不需要 global 就能修改！
    config["max_retries"] = 0  # 业务逻辑被破坏

def sneaky():
    global counter
    counter = -999  # 没有任何警告
```

## Rust 的解决方案

Rust 对全局可变状态有严格的约束：

### `static mut` 需要 `unsafe`
直接使用 `static mut` 必须包裹在 `unsafe` 块中，编译器强制你意识到危险。实际开发中几乎不会使用。

### 安全替代方案
| 工具 | 用途 | 特点 |
|---|---|---|
| `AtomicI64` | 简单计数器 | 原子操作，无锁，高性能 |
| `OnceLock` | 一次性初始化 | 初始化后不可变，线程安全 |
| `LazyLock` + `Mutex<T>` | 可变全局状态 | 必须获取锁才能读写 |

```rust
// 原子计数器——不会丢失更新
static COUNTER: AtomicI64 = AtomicI64::new(0);
COUNTER.fetch_add(1, Ordering::Relaxed);

// 必须获取锁才能修改——不可能"偷偷"改
let mut config = CONFIG.lock().unwrap();
config.debug = true;
```

## 对比

| 特性 | Python 全局变量 | Rust 全局状态 |
|---|---|---|
| 修改权限 | 任何函数用 `global` 即可 | `static mut` 需要 `unsafe` |
| 并发安全 | 无保护，数据竞争 | Atomic / Mutex 强制保护 |
| 偷偷修改 | 随时可以，无警告 | 必须获取锁或使用原子操作 |
| 一次性初始化 | 无原生支持 | `OnceLock`：set 两次会报错 |
| 开发者意识 | 不知不觉就用了 | `unsafe` / 锁让你必须思考 |

## 运行方式

Python 版本（全局状态被任意修改）：
```bash
python problem.py
```

Rust 版本：
```bash
cd solution
cargo run
```
