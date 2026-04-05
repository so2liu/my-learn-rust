//! 示例: select 竞争后输家自动停止 — tokio::select! 的优势
//!
//! tokio::select! 驱动的是内联 Future（非 spawned 任务），
//! 当某个分支完成时，其他分支的 Future 被自动 drop = 停止执行。
//!
//! 重要区别：
//! - tokio::select! 中的 Future 是内联的，drop 即停止
//! - tokio::spawn 创建的任务是独立调度的，drop JoinHandle 只是分离
//!   如果需要取消 spawned 任务，必须调用 handle.abort()
//!
//! 本示例展示的是 select!（内联 Future）的场景，
//! 这是 Rust 中"竞争多个操作取最快结果"的惯用模式。

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::sleep;

/// 模拟调用一个 API
async fn call_api(name: &str, delay_ms: u64, work_counter: Arc<AtomicU32>) -> String {
    println!("[{name}] 开始请求");

    let steps = delay_ms / 100;
    for _ in 0..steps {
        sleep(Duration::from_millis(100)).await;
        // 如果 Future 在上面的 .await 点被 drop，下面的代码不会执行
        work_counter.fetch_add(1, Ordering::Relaxed);
    }

    println!("[{name}] 请求完成");
    format!("{name} 的响应数据")
}

#[tokio::main]
async fn main() {
    // === tokio::select! 自动取消输家（内联 Future）===
    println!("=== tokio::select! 自动取消输家 ===\n");

    let counter_a = Arc::new(AtomicU32::new(0));
    let counter_b = Arc::new(AtomicU32::new(0));
    let counter_c = Arc::new(AtomicU32::new(0));

    // select! 同时驱动三个 Future，第一个完成时自动 drop 其他两个
    // 注意：这里的 Future 是内联的（不是 tokio::spawn），
    // 所以 drop = 立即停止
    let result = tokio::select! {
        result = call_api("api_a", 500, counter_a.clone()) => {
            println!("赢家: api_a");
            result
        }
        result = call_api("api_b", 1500, counter_b.clone()) => {
            println!("赢家: api_b");
            result
        }
        result = call_api("api_c", 3000, counter_c.clone()) => {
            println!("赢家: api_c");
            result
        }
    };

    println!("\n结果: {result}");

    // 等一会儿，验证输家确实停止了
    let b_at_win = counter_b.load(Ordering::Relaxed);
    let c_at_win = counter_c.load(Ordering::Relaxed);
    sleep(Duration::from_secs(2)).await;

    println!("\n工作计数:");
    println!(
        "  api_a: {} 步（赢家，完成了全部工作）",
        counter_a.load(Ordering::Relaxed)
    );
    println!(
        "  api_b: 赢家产生时 {} 步, 2秒后 {} 步（未增长 — 已停止）",
        b_at_win,
        counter_b.load(Ordering::Relaxed)
    );
    println!(
        "  api_c: 赢家产生时 {} 步, 2秒后 {} 步（未增长 — 已停止）",
        c_at_win,
        counter_c.load(Ordering::Relaxed)
    );

    // === 对比：tokio::spawn 的行为 ===
    println!("\n\n=== 对比：tokio::spawn 需要手动 abort ===\n");
    println!("注意：如果使用 tokio::spawn 创建任务（类似 Python 的 create_task），");
    println!("drop JoinHandle 只是分离任务，不会停止它。");
    println!("必须调用 handle.abort() 才能取消。\n");

    let counter_spawned = Arc::new(AtomicU32::new(0));
    let c = counter_spawned.clone();
    let handle = tokio::spawn(async move {
        call_api("spawned-api", 5000, c).await
    });

    sleep(Duration::from_millis(500)).await;
    let count_before = counter_spawned.load(Ordering::Relaxed);
    println!("abort 前的工作计数: {count_before}");

    // abort() 取消 spawned 任务
    handle.abort();
    sleep(Duration::from_secs(1)).await;
    let count_after = counter_spawned.load(Ordering::Relaxed);
    println!("abort 后等待1秒的工作计数: {count_after}（未增长 — 已停止）");

    println!("\n=== 总结 ===");
    println!("Rust 的竞争模式:");
    println!("  1. tokio::select! — 内联 Future，输家自动 drop，零样板代码");
    println!("  2. tokio::spawn + abort() — spawned 任务，需手动取消但不可被拒绝");
    println!("  3. 两种方式都比 Python 安全：取消不可被捕获和吞掉");
}
