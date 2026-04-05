//! 示例: async 任务取消后的资源清理 — Rust 的 Drop 保证
//!
//! 在 Rust 中，取消一个 async 任务 = drop 这个 Future。
//! Drop 是确定性的、不可阻止的。配合 Drop trait，
//! 资源清理可以在编译期得到保证。
//!
//! 对比 Python:
//! - Python 的 task.cancel() 发送 CancelledError，可以被捕获并吞掉
//! - Rust 的 drop 是直接销毁 Future，无法"拒绝"被取消
//!
//! 注意: Drop trait 是同步的。对于需要 async 清理的资源（如 graceful shutdown），
//! 仍然需要显式的关闭逻辑。但 Drop 保证了基础资源（内存、文件描述符等）不会泄漏。

use std::time::Duration;
use tokio::time::sleep;

/// 模拟一个数据库连接，实现了 Drop trait
struct Connection {
    name: String,
}

impl Connection {
    fn new(name: &str) -> Self {
        println!("[{}] 连接已打开", name);
        Self {
            name: name.to_string(),
        }
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        // ✅ Drop trait 保证：无论 Future 如何被取消，这里一定会执行
        // 不像 Python 的 CancelledError 可以被吞掉
        println!("[{}] 连接已关闭（Drop 自动清理）", self.name);
    }
}

/// 一个持有连接的 async 任务
async fn worker_with_connection(conn: Connection) {
    // conn 的生命周期绑定到这个 Future
    // 当 Future 被 drop 时，conn 也会被 drop，触发 Connection::drop
    loop {
        println!("[{}] 正在工作...", conn.name);
        sleep(Duration::from_secs(1)).await;
    }
}

#[tokio::main]
async fn main() {
    // === 示例 1: tokio::select! 取消 Future ===
    println!("=== 示例 1: tokio::select! 取消 Future ===\n");
    {
        let conn = Connection::new("select-conn");

        // select! 会运行两个 Future，当其中一个完成时 drop 另一个
        tokio::select! {
            _ = worker_with_connection(conn) => {
                println!("worker 完成了（不会发生，因为是无限循环）");
            }
            _ = sleep(Duration::from_secs(2)) => {
                println!("\n超时！select! 会自动 drop worker Future");
                // worker Future 被 drop → conn 被 drop → "连接已关闭" 自动打印
            }
        }
    }

    // === 示例 2: handle.abort() 取消 spawned 任务 ===
    println!("\n=== 示例 2: handle.abort() 取消 spawned 任务 ===\n");
    {
        // 注意：tokio::spawn 创建的任务与 Python 的 create_task 类似——
        // 它们是独立调度的，drop JoinHandle 只是"分离"任务，不会取消它。
        // 必须调用 handle.abort() 才能取消 spawned 任务。
        // 但关键区别是：abort() 不可被拒绝（不像 Python 的 CancelledError 可以被捕获）
        let handle = tokio::spawn(async {
            let _conn = Connection::new("spawned-conn");
            loop {
                println!("[spawned-conn] 正在工作...");
                sleep(Duration::from_secs(1)).await;
            }
        });

        sleep(Duration::from_secs(2)).await;

        // abort() 取消任务 — 任务在下一个 .await 点停止，Drop 保证资源清理
        println!("\n调用 handle.abort()...");
        handle.abort();

        match handle.await {
            Ok(_) => println!("任务正常完成"),
            Err(e) if e.is_cancelled() => {
                println!("任务已被取消，资源已通过 Drop 自动清理")
            }
            Err(e) => println!("任务出错: {e}"),
        }
    }

    println!("\n=== 总结 ===");
    println!("Rust 的取消机制:");
    println!("  1. 内联 Future: drop 即停止（select! 自动完成）");
    println!("  2. Spawned 任务: abort() 取消，不可被拒绝");
    println!("  3. Drop trait 保证资源清理是确定性的");
    println!("  4. 注意: 取消发生在 .await 点，同步阻塞代码会延迟取消");
    println!("  5. 注意: Drop 是同步的，async 资源清理仍需显式处理");
}
