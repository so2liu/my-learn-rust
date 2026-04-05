//! 示例 4: async 任务间共享可变状态 — Rust 要求显式加锁
//!
//! 在 Rust 中，你无法在两个 async task 里同时持有 &mut HashMap。
//! 编译器会强制你使用 Arc<Mutex<T>> 或 Arc<RwLock<T>>，
//! 让"共享可变状态"这件事在代码中一目了然。
//!
//! 更重要的是：锁的粒度由你精确控制。
//! 你可以选择把"检查 + 扣减"放在同一个锁区间内，
//! 从而避免 Python 版本中 check-then-act 的 TOCTOU 竞态。

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

#[tokio::main]
async fn main() {
    let inventory = Arc::new(Mutex::new(HashMap::from([
        ("widget".to_string(), 10_i32),
    ])));

    let mut handles = vec![];

    for order_id in 0..10 {
        let inventory = Arc::clone(&inventory);
        handles.push(tokio::spawn(async move {
            process_order(order_id, &inventory, "widget", 3).await;
        }));
    }

    for h in handles {
        h.await.unwrap();
    }

    let inv = inventory.lock().await;
    println!("\n最终库存: {}", inv["widget"]);
    // 永远 >= 0，因为检查和扣减在同一个锁区间内
}

async fn process_order(
    order_id: i32,
    inventory: &Arc<Mutex<HashMap<String, i32>>>,
    item: &str,
    quantity: i32,
) {
    // 关键：lock() 的范围覆盖了"检查 + 扣减"整个操作
    // 这就消除了 TOCTOU（Time-of-check to time-of-use）竞态
    let mut inv = inventory.lock().await;

    let current = *inv.get(item).unwrap_or(&0);
    if current < quantity {
        println!("订单 {order_id}: 库存不足 (剩余 {current})");
        return;
    }

    // 模拟异步 I/O —— 注意：这里故意在锁内 sleep
    // 实际生产代码中你会想缩小锁范围，但关键是：
    // Rust 让你"必须思考锁的范围"，而 Python 根本没有锁
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;

    inv.insert(item.to_string(), current - quantity);
    println!("订单 {order_id}: 成功购买 {quantity} 个 {item}, 剩余 {}", current - quantity);

    // MutexGuard 在这里 drop，自动释放锁
}
