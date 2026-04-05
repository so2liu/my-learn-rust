# 并发迭代时修改集合

## Python 的问题

Python 在迭代集合时修改集合，行为不一致且危险：

### dict / set：RuntimeError
```python
for user_id, name in users.items():
    if name == "Bob":
        del users[user_id]  # RuntimeError: dictionary changed size during iteration
```
至少能发现问题，但只在运行时才报错。

### list：静默产生错误结果（最危险！）
```python
numbers = [2, 4, 6, 1, 3, 8, 5, 10, 7, 9]
for n in numbers:
    if n % 2 == 0:
        numbers.remove(n)  # 删除后后面的元素前移，迭代器跳过下一个
# 期望: [1, 3, 5, 7, 9]，实际: [4, 1, 3, 5, 7, 9]  -- 4 残留了！
```
list 不会报错，而是静默给出错误结果。这种 bug 最难排查。

## Rust 的解决方案

Rust 的 borrow checker 在**编译时**就阻止了这类问题。核心规则：
- 迭代器持有 `&` (不可变借用)
- 修改集合需要 `&mut` (可变借用)
- 同一时刻不能同时持有 `&` 和 `&mut`

```rust
for (id, name) in users.iter() {   // 不可变借用
    users.remove(id);               // 需要可变借用 -> 编译错误！
}
```

### 正确的做法
| 操作 | 方法 |
|---|---|
| 就地过滤删除 | `vec.retain(\|x\| 条件)` |
| 创建新集合 | `iter().filter().collect()` |
| 迭代后添加 | 先收集，再 `extend` |

## 对比

| 特性 | Python | Rust |
|---|---|---|
| dict 迭代时修改 | RuntimeError（运行时） | 编译错误 |
| list 迭代时修改 | **静默错误结果** | 编译错误 |
| set 迭代时修改 | RuntimeError（运行时） | 编译错误 |
| 发现时机 | 运行时（或永远发现不了） | 编译时 |
| 安全过滤 | 列表推导式（新建对象） | `retain` / `filter().collect()` |

## 运行方式

Python 版本（RuntimeError + 静默错误）：
```bash
python problem.py
```

Rust 版本：
```bash
cd solution
cargo run
```
