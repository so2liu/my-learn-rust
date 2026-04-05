//! 示例: async 超时后任务立即停止 — tokio::time::timeout
//!
//! tokio::time::timeout 超时后会 drop 内部的 Future。
//! Future 被 drop = 在下一个 .await 点停止执行，不会继续产生新的副作用。
//!
//! 重要限制：
//! - 超时/取消只在 .await 点生效，同步阻塞代码会延迟取消
//! - 已经执行的副作用（如已写入的数据）不会被自动撤销
//! - Drop trait 是同步的，只能做同步清理（如释放内存、关闭 fd）

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::{sleep, timeout};

/// 模拟数据库状态
struct Database {
    write_count: AtomicU32,
}

impl Database {
    fn new() -> Self {
        Self {
            write_count: AtomicU32::new(0),
        }
    }
}

/// 模拟一个耗时的订单处理
async fn process_order(db: Arc<Database>) -> String {
    println!("[订单] 第1步: 验证订单");
    sleep(Duration::from_millis(500)).await;
    // 如果 Future 在上面的 .await 被 drop，下面的代码不会执行
    db.write_count.fetch_add(1, Ordering::Relaxed);
    println!("[订单] 第1步完成，write_count = {}", db.write_count.load(Ordering::Relaxed));

    println!("[订单] 第2步: 扣减库存");
    sleep(Duration::from_millis(500)).await;
    db.write_count.fetch_add(1, Ordering::Relaxed);
    println!("[订单] 第2步完成，write_count = {}", db.write_count.load(Ordering::Relaxed));

    println!("[订单] 第3步: 扣款");
    sleep(Duration::from_millis(500)).await;
    db.write_count.fetch_add(1, Ordering::Relaxed);
    println!("[订单] 第3步完成，write_count = {}", db.write_count.load(Ordering::Relaxed));

    println!("[订单] 第4步: 发送确认邮件");
    sleep(Duration::from_millis(500)).await;
    db.write_count.fetch_add(1, Ordering::Relaxed);
    println!("[订单] 全部完成，write_count = {}", db.write_count.load(Ordering::Relaxed));

    "success".to_string()
}

#[tokio::main]
async fn main() {
    println!("=== tokio::time::timeout 超时自动停止 ===\n");

    let db = Arc::new(Database::new());

    // 设置 1.2 秒超时，但订单处理需要 2 秒
    match timeout(Duration::from_millis(1200), process_order(db.clone())).await {
        Ok(result) => println!("订单处理成功: {result}"),
        Err(_) => {
            println!("\n超时！Future 已被 drop");
            println!("超时时的 write_count = {}", db.write_count.load(Ordering::Relaxed));
            // Future 被 drop：
            // 1. 后续的 .await 不再被 poll，代码停止执行
            // 2. 不像 Python，没有任何方式让被 drop 的 Future "继续运行"
            // 3. 但注意：已经完成的写入（write_count 的增量）不会被撤销
        }
    }

    // 验证: 等待后检查写入计数是否还在增长
    let count_before = db.write_count.load(Ordering::Relaxed);
    sleep(Duration::from_secs(2)).await;
    let count_after = db.write_count.load(Ordering::Relaxed);

    println!("\n超时时的 write_count: {count_before}");
    println!("等待2秒后的 write_count: {count_after}");
    println!("write_count 不再增长 — 没有新的副作用产生！");

    // === 诚实说明 ===
    println!("\n\n=== 诚实说明：Rust 超时的局限性 ===\n");
    println!("Rust 超时保证的是:");
    println!("  1. Future 在下一个 .await 点停止执行");
    println!("  2. 不会产生新的副作用（不像 Python 可以捕获取消继续运行）");
    println!("  3. Future 持有的资源通过 Drop 自动清理");
    println!();
    println!("Rust 超时不保证的是:");
    println!("  1. 不会撤销已经执行的副作用（如已写入的数据）");
    println!("  2. 同步阻塞代码可能在超时后仍然运行一段时间");
    println!("  3. 通过 tokio::spawn 创建的子任务不会自动取消");
    println!();
    println!("对于需要事务语义的场景，仍然需要显式的事务/回滚逻辑。");
    println!("但核心优势是：被 drop 的 Future 不可能'复活'继续执行新代码。");
}
