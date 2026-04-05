# async 递归需要显式 Pin

## Python 的问题

Python 允许你毫无障碍地编写 async 递归：

```python
async def sum_tree(node):
    total = node.value
    for child in node.children:
        total += await sum_tree(child)  # 语法上完全没问题
    return total
```

这看起来很方便，但隐藏了一个根本问题：**每次递归调用都在调用栈上创建新帧**，当树太深时会触发 `RecursionError`，而且完全没有编译期保护。

Python 的问题：
1. async 递归写起来毫无障碍（这既是优点也是缺点）
2. 每个 coroutine 隐式在堆上分配，但调用栈仍然受限于 `sys.getrecursionlimit()`
3. 没有任何静态检查能提前告诉你"递归 Future 的大小是无限的"
4. 只有运行时崩溃才能发现问题

## Rust 的解决方案

在 Rust 中，async fn 返回的 Future 的大小必须在编译期确定。如果 async fn 递归调用自身，Future 的大小就依赖于自身，形成无限大小的类型——**编译器直接报错**：

```text
error[E0733]: recursion in an async fn requires boxing
  |     async fn sum_tree(node: &TreeNode) -> i64 {
  |                                           ^^^ recursive async fn
  = note: a recursive `async fn` call must introduce indirection
          such as `Box::pin` to avoid an infinitely sized future
```

### 方法一：手动 Box::pin（理解原理）

```rust
fn sum_tree(node: &TreeNode) -> Pin<Box<dyn Future<Output = i64> + '_>> {
    Box::pin(async move {
        let mut total = node.value;
        for child in &node.children {
            total += sum_tree(child).await;
        }
        total
    })
}
```

把递归的 Future 放到堆上（Box），大小变成固定的指针大小。`Pin` 确保 Future 不会被移动（async 代码中的自引用需要这个保证）。

### 方法二：使用 async-recursion 宏（推荐）

```rust
#[async_recursion]
async fn sum_tree(node: &TreeNode) -> i64 {
    let mut total = node.value;
    for child in &node.children {
        total += sum_tree(child).await;
    }
    total
}
```

`#[async_recursion]` 宏自动帮你加上 Box::pin，语法和 Python 一样自然，但底层是显式的堆分配。

### 为什么 Rust 更安全？

Rust 的核心优势在**编译期**：编译器直接拒绝未经处理的递归 async fn，强制你用 Box::pin 承认堆分配。Python 则完全没有编译期检查。

运行时方面，Box::pin 将 Future 放在堆上，但 poll 调用链仍然是递归的，所以极深的树仍有 stack overflow 的可能。不过 Rust 的默认栈大小（8MB）比 Python 的默认递归限制（1000）宽松得多——这个例子中深度 5000 的树可以正常遍历，而 Python 在约 1000 就会崩溃。

## 对比

| | Python | Rust |
|---|--------|------|
| async 递归语法 | 毫无障碍，和普通递归一样 | 编译报错，要求显式 Box::pin |
| 编译期检查 | 无 | 强制你处理递归 Future 的大小问题 |
| 深度限制 | 受 `sys.getrecursionlimit()` 限制（默认 1000） | 受栈大小限制（默认 8MB，远大于 Python） |
| 堆分配 | 隐式（你不知道代价） | 显式（Box::pin 让你清楚知道） |
| 错误时机 | 运行时 RecursionError | 编译时 E0733 |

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
