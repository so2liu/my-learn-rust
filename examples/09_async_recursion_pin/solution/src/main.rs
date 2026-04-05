//! 示例: async 递归需要显式 Pin — Rust 强制你承认堆分配
//!
//! 在 Rust 中，async fn 返回的 Future 的大小必须在编译期确定。
//! 如果 async fn 递归调用自身，编译器会发现 Future 的大小依赖于自身，
//! 形成无限大小的类型 — 编译直接报错。
//!
//! 解决方法是用 Box::pin 将递归的 Future 放到堆上，
//! 这样 Future 的大小就变成了固定的指针大小。
//!
//! 与 Python 的区别：
//! - Python: 随便写 async 递归，运行时才可能 RecursionError
//! - Rust: 编译期强制你用 Box::pin，让你明确知道这里有堆分配

use async_recursion::async_recursion;

/// 简单的树节点
struct TreeNode {
    value: i64,
    children: Vec<TreeNode>,
}

// ============================================================
// 方法一：手动 Box::pin（理解原理）
// ============================================================

/// 如果不用 Box::pin，编译器会报错：
///
/// ```text
/// error[E0733]: recursion in an async fn requires boxing
///   --> src/main.rs
///   |
///   |     async fn sum_tree_wrong(node: &TreeNode) -> i64 {
///   |                                                 ^^^ recursive async fn
///   |
///   = note: a]recursive `async fn` call must introduce indirection such as
///           `Box::pin` to avoid an infinitely sized future
/// ```
///
/// 编译器明确告诉你问题所在，以及解决方案！

/// 手动使用 Box::pin 实现 async 递归
fn sum_tree_manual(node: &TreeNode) -> std::pin::Pin<Box<dyn std::future::Future<Output = i64> + '_>> {
    // 注意：这里用的是 fn，不是 async fn
    // 返回类型是 Pin<Box<dyn Future>> — 显式的堆分配
    Box::pin(async move {
        let mut total = node.value;
        for child in &node.children {
            total += sum_tree_manual(child).await;
        }
        total
    })
}

// ============================================================
// 方法二：使用 async-recursion 宏（推荐，更简洁）
// ============================================================

/// 使用 #[async_recursion] 宏，自动帮你加上 Box::pin
/// 底层做的事情和手动版本完全一样，只是语法更干净
#[async_recursion]
async fn sum_tree(node: &TreeNode) -> i64 {
    let mut total = node.value;
    for child in &node.children {
        total += sum_tree(child).await; // ← 看起来和 Python 一样自然
    }
    total
}

/// 构建一棵正常的小树
fn build_normal_tree() -> TreeNode {
    TreeNode {
        value: 1,
        children: vec![
            TreeNode {
                value: 2,
                children: vec![
                    TreeNode { value: 4, children: vec![] },
                    TreeNode { value: 5, children: vec![] },
                ],
            },
            TreeNode {
                value: 3,
                children: vec![TreeNode { value: 6, children: vec![] }],
            },
        ],
    }
}

/// 构建一棵深树（链式结构）
fn build_deep_tree(depth: usize) -> TreeNode {
    let mut root = TreeNode {
        value: depth as i64 + 1,
        children: vec![],
    };
    for i in (0..depth).rev() {
        root = TreeNode {
            value: i as i64 + 1,
            children: vec![root],
        };
    }
    root
}

#[tokio::main]
async fn main() {
    // 正常的小树
    let tree = build_normal_tree();
    let result = sum_tree(&tree).await;
    println!("正常树的和: {result}"); // 输出: 21

    // 手动 Box::pin 版本
    let result_manual = sum_tree_manual(&tree).await;
    println!("手动 Box::pin 版本: {result_manual}"); // 同样输出: 21

    // 深树 — Box::pin 将 Future 放在堆上，但 poll 链仍然是递归的，
    // 所以极深的树仍然可能 stack overflow。
    // 不过比 Python 的默认 1000 深度限制要宽松得多。
    println!("\n遍历深度为 5000 的树...");
    let deep_tree = build_deep_tree(5000);
    let result = sum_tree(&deep_tree).await;
    println!("深度 5000 的树的和: {result}");
    // ✅ 正常完成！Python 在 ~1000 深度就会 RecursionError

    // 关键点总结：
    // - Box::pin 解决的是编译期问题（Future 大小无限）
    // - 运行时的调用栈深度仍然有限，但比 Python 的默认限制高得多
    // - 对于真正超深的递归，需要改用迭代算法（任何语言都一样）
}
