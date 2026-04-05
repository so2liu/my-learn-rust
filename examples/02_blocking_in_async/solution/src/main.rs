//! 示例: 在 async 中调用阻塞函数 — Rust 如何帮你区分
//!
//! Rust 的类型系统天然区分了"同步函数"和"异步函数"：
//! - fn foo() -> T          同步
//! - async fn bar() -> T    返回 impl Future<Output = T>
//!
//! 虽然 Rust 无法在编译期完全阻止你在 async 中调用阻塞函数，
//! 但它提供了比 Python 强得多的防护：
//! 1. 类型签名清晰区分同步/异步，代码审查一眼看出
//! 2. tokio 提供 spawn_blocking 来正确处理阻塞调用
//! 3. 社区 lint 工具（clippy）可以检测 async 中的常见阻塞调用

use std::time::Instant;

async fn fast_task() {
    println!("[fast] 开始");
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    println!("[fast] 完成");
}

/// 模拟一个 CPU 密集型的阻塞操作
fn heavy_computation() -> String {
    // 注意：这是 fn，不是 async fn
    // 函数签名本身就告诉你：这是同步阻塞的
    std::thread::sleep(std::time::Duration::from_secs(3));
    "计算结果".to_string()
}

async fn slow_task_wrong() {
    println!("[slow-wrong] 开始");
    // ❌ 直接在 async 中调用阻塞函数 — 和 Python 一样会卡住运行时
    // 但至少从函数签名上你能看到 heavy_computation() 不是 async 的
    let _result = heavy_computation();
    println!("[slow-wrong] 完成");
}

async fn slow_task_correct() {
    println!("[slow-correct] 开始");
    // ✅ 正确做法：spawn_blocking 把阻塞操作转移到专用线程池
    let result = tokio::task::spawn_blocking(|| {
        heavy_computation()
    })
    .await
    .unwrap();
    println!("[slow-correct] 完成: {result}");
}

#[tokio::main]
async fn main() {
    // ❌ 错误版本 — fast_task 被阻塞
    println!("=== 错误版本 ===");
    let start = Instant::now();
    tokio::join!(fast_task(), slow_task_wrong());
    println!("耗时: {:.1}s\n", start.elapsed().as_secs_f64());

    // ✅ 正确版本 — fast_task 和 slow_task 真正并发
    println!("=== 正确版本 ===");
    let start = Instant::now();
    tokio::join!(fast_task(), slow_task_correct());
    println!("耗时: {:.1}s", start.elapsed().as_secs_f64());
}
