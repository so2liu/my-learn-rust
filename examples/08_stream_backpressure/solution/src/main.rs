//! 示例: tokio::sync::mpsc::channel 天然提供背压
//!
//! 在 Rust/tokio 中，mpsc::channel(bound) 是有界的 — 必须指定容量。
//! 当 channel 满了，sender.send().await 会自动等待，直到消费者取走数据。
//!
//! 与 Python 的关键区别：
//! - Python: asyncio.Queue() 默认无界，需要主动加 maxsize
//! - Rust: mpsc::channel() 必须指定容量，背压是默认行为
//!        （无界版本是 mpsc::unbounded_channel()，需要主动选择）

use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// 演示有界 channel 的背压效果
async fn demo_bounded_channel() {
    println!("=== 有界 channel：背压是默认行为 ===\n");

    // ✅ 必须指定容量 — 编译器强制你思考背压
    let (tx, mut rx) = mpsc::channel::<i32>(3);
    let start = Instant::now();

    // 生产者任务
    let producer = tokio::spawn(async move {
        for i in 0..20 {
            // 当 channel 满了（3 个 item），这里会自动等待
            // 不需要任何额外代码，背压是内置的
            tx.send(i).await.unwrap();
            let elapsed = start.elapsed().as_secs_f64();
            println!("[{elapsed:.2}s] [生产者] 发送 {i}");
        }
        // tx 被 drop，channel 关闭
        println!("[生产者] 发送完毕，channel 关闭");
    });

    // 消费者任务
    let consumer = tokio::spawn(async move {
        let mut processed = 0;
        // rx.recv() 在 channel 关闭且为空时返回 None
        while let Some(item) = rx.recv().await {
            // 慢速消费：500ms
            tokio::time::sleep(Duration::from_millis(500)).await;
            processed += 1;
            let elapsed = start.elapsed().as_secs_f64();
            println!("[{elapsed:.2}s] [消费者] 处理完 {item}");
        }
        println!("[消费者] 共处理 {processed} 个 item");
    });

    // 等待两个任务完成
    let _ = tokio::join!(producer, consumer);
}

/// 对比：无界 channel（需要主动选择，类似 Python 的默认行为）
async fn demo_unbounded_channel() {
    println!("\n=== 无界 channel：需要主动选择 ===\n");

    // ⚠️ unbounded_channel 没有背压 — 类似 Python 的 asyncio.Queue()
    // 但关键区别是：在 Rust 中你必须主动选择 unbounded，
    // 而在 Python 中无界是默认的
    let (tx, mut rx) = mpsc::unbounded_channel::<i32>();
    let start = Instant::now();

    let producer = tokio::spawn(async move {
        for i in 0..10 {
            // unbounded_send 是同步的，永远不会等待
            tx.send(i).unwrap();
            let elapsed = start.elapsed().as_secs_f64();
            println!("[{elapsed:.2}s] [生产者] 发送 {i}（无背压！）");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        println!("[生产者] 发送完毕");
    });

    let consumer = tokio::spawn(async move {
        let mut processed = 0;
        while let Some(item) = rx.recv().await {
            tokio::time::sleep(Duration::from_millis(500)).await;
            processed += 1;
            let elapsed = start.elapsed().as_secs_f64();
            println!("[{elapsed:.2}s] [消费者] 处理完 {item}");
        }
        println!("[消费者] 共处理 {processed} 个 item");
    });

    let _ = tokio::join!(producer, consumer);
}

#[tokio::main]
async fn main() {
    demo_bounded_channel().await;
    demo_unbounded_channel().await;

    println!("\n=== 总结 ===");
    println!("Rust 的 mpsc::channel(N) 强制你指定容量，背压是默认行为。");
    println!("如果你真的需要无界 channel，必须主动选择 unbounded_channel()。");
    println!("Python 正好相反：asyncio.Queue() 默认无界，需要主动加 maxsize。");
}
