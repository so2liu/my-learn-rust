//! 示例 2: 忘记 .await — Rust 编译器会警告你
//!
//! 在 Rust 中，async fn 返回的是 impl Future<Output = T>。
//! 如果你不 .await 它，拿到的类型是 Future 而不是 T，
//! 后续任何用到 T 的操作都会产生类型错误 —— 编译直接失败。
//!
//! 即使你完全不使用返回值，编译器也会发出 #[must_use] 警告：
//! "unused implementer of `Future` that must be used"

use std::collections::HashMap;

async fn fetch_user(user_id: i32) -> HashMap<String, String> {
    // 模拟异步数据库查询
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    let mut user = HashMap::new();
    user.insert("id".to_string(), user_id.to_string());
    user.insert("name".to_string(), "Alice".to_string());
    user
}

async fn process() {
    // ❌ 如果你忘了 .await：
    //
    // let user = fetch_user(1);  // 类型是 impl Future<HashMap<...>>
    // println!("{}", user["name"]);  // 编译错误！Future 没有 Index trait
    //
    // 编译器会同时给你两个信号：
    // 1. 类型不匹配错误：你想用 HashMap 的方式操作 Future
    // 2. #[must_use] 警告：这个 Future 没有被使用

    // ✅ 正确写法：
    let user = fetch_user(1).await; // 类型是 HashMap<String, String>
    println!("找到用户: {}", user["name"]); // 正常工作
}

#[tokio::main]
async fn main() {
    process().await;
}
