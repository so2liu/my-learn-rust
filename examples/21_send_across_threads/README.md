# 跨线程发送非线程安全对象 — Send / Sync

## Python 的问题

Python 的 `threading` 模块没有任何机制阻止你把非线程安全的对象传到另一个线程。你可以：

1. **把同一个 socket 传给 5 个线程** —— 多线程并发读写同一个 socket，行为未定义
2. **把 sqlite3.Connection 传给子线程** —— 默认会报 `ProgrammingError`，但很多人会设置 `check_same_thread=False` 来"修复"这个错误，然后在生产环境遇到数据损坏

Python 的 `check_same_thread` 就是一个典型的"运行时检查"：
- 默认开启，但只在调用时检查，不在传递时检查
- 可以被开发者手动关闭
- 关闭后，多线程写入导致的数据损坏可能几天后才发现

## Rust 如何防住

Rust 有两个 **marker trait**（零开销的编译期标记）：

### `Send` — 所有权可以跨线程转移

如果 `T: Send`，那么把一个 `T` 的值 **move** 到另一个线程是安全的。

### `Sync` — 可以被多个线程同时引用

如果 `T: Sync`，那么 `&T`（不可变引用）可以安全地被多个线程同时持有。

### 实际效果

```rust
use std::rc::Rc;

let data = Rc::new(vec![1, 2, 3]);
thread::spawn(move || {
    println!("{:?}", data);
});
// error[E0277]: `Rc<Vec<i32>>` cannot be sent between threads safely
```

`Rc` 的引用计数用的是普通整数（非原子操作），跨线程使用会导致引用计数出错。Rust 的做法是：**直接不给 `Rc` 实现 `Send` trait**。编译器看到你试图把 `Rc` move 到 `thread::spawn` 的闭包里，立刻拒绝。

修复方法：用 `Arc`（Atomic Reference Counting），它的引用计数是原子操作，实现了 `Send + Sync`。

### 这为什么比运行时检查好

| | Python (`check_same_thread`) | Rust (`Send` / `Sync`) |
|---|-----|------|
| 检查时机 | 运行时，调用方法时 | 编译时，传递对象时 |
| 能否绕过 | 可以（`check_same_thread=False`） | 不能（除非 `unsafe`） |
| 适用范围 | 仅 sqlite3 这一个库 | **所有类型**，自动推导 |
| 自定义类型 | 没有检查机制 | 编译器自动推导是否 Send/Sync |

最后一点特别重要：当你定义一个新的 struct 时，Rust 编译器会根据它的字段自动推导出这个 struct 是否 `Send` 和 `Sync`。如果它包含了一个 `Rc` 字段，那整个 struct 就自动不是 `Send` 的。你不需要写任何额外代码，也不需要手动标注。

## 运行方式

```bash
# Rust 版本 — 取消注释 Rc 部分的代码，观察编译错误
cd solution && cargo run
```
