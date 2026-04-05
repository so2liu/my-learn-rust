# async task 持有的引用比数据活得久

## Python 的问题

Python 的 async task 可以自由捕获外部变量的引用。GC 通常会保活被引用的对象，但这并不总是安全的：

```python
current = {}
for i, cfg in enumerate(configs):
    current["endpoint"] = cfg["endpoint"]
    tasks.append(asyncio.create_task(process(current, i)))
```

所有 task 共享同一个 `current` 字典对象。由于 `asyncio.create_task` 只是调度 task，不会立即执行，等到 task 开始运行时，`current` 已经被修改成最后一个 config 的值。

更危险的场景包括：
- **numpy array view**：底层 buffer 被释放后，view 指向无效内存
- **mmap**：文件关闭后，映射区域不再有效
- **数据库连接**：连接池回收后，持有连接的 task 会出错

Python 的修复方式是手动 `.copy()`，但没有任何机制强制你这么做。

## Rust 如何防住

Rust 的 `tokio::spawn` 要求 future 满足 `'static` 生命周期，与 `thread::spawn` 的要求一致：

1. **不能借用局部变量** —— async task 可能在创建它的函数返回后才完成，局部变量已被销毁
2. **必须 `move` 或 `clone`** —— 编译器强制你选择：移交所有权还是克隆一份
3. **悬垂引用不可能存在** —— 编译期直接拒绝

三种正确写法：

- **`clone` + `move`**：每个 task 拥有独立的数据副本，最简单
- **`Arc` 共享**：数据较大时，用原子引用计数共享只读数据
- **不用 `spawn`**：如果所有 future 在当前函数内完成，可以用 `join_all` 等方式并发执行，无需 `'static` 约束

## 对比表

| | Python | Rust |
|---|--------|------|
| task 能否借用局部变量 | 可以（GC 保活对象） | 不可以（`'static` 约束） |
| 循环中创建 task | 共享同一个可变对象，静默出错 | 编译器要求 `clone` 或 `move` |
| 悬垂引用 | GC 通常保活，但 numpy/mmap 等例外 | 编译期阻止，不可能发生 |
| 修复方式 | `.copy()`（没人强制） | `clone` + `move` 或 `Arc`（不做就编译不过） |
| 发现 bug 的时机 | 运行时（可能只在特定条件下复现） | 编译时 |

## 运行方式

```bash
# Python 版本 — 观察 task 共享可变对象的 bug
python problem.py

# Rust 版本
cd solution && cargo run
```
