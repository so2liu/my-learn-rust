/// 解决方案演示：Rust mpsc channel 的自然关闭通知
///
/// 当所有 `Sender` 被 drop 后，`Receiver::recv()` 会返回 `Err(RecvError)`，
/// `Receiver` 的迭代器会自然终止。
/// 不需要哨兵值，不需要超时，不需要知道生产者数量。
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    println!("=== 演示：Rust mpsc channel 的自然关闭通知 ===\n");

    // --- 场景1：单生产者，recv 返回 Err 表示 channel 关闭 ---
    println!("--- 场景1：单生产者，显式检查 recv 返回值 ---");
    {
        let (tx, rx) = mpsc::channel();

        let producer = thread::spawn(move || {
            for item in ["数据A", "数据B", "数据C"] {
                tx.send(item.to_string()).unwrap();
                println!("[生产者] 发送: {}", item);
                thread::sleep(Duration::from_millis(100));
            }
            println!("[生产者] 完成，tx 将被 drop");
            // tx 在这里被 drop，channel 自动关闭
        });

        // 消费者：循环接收直到 channel 关闭
        loop {
            match rx.recv() {
                Ok(item) => println!("[消费者] 收到: {}", item),
                Err(_) => {
                    println!("[消费者] channel 已关闭，所有生产者已退出");
                    break;
                }
            }
        }

        producer.join().unwrap();
    }

    // --- 场景2：多生产者，使用迭代器自然终止 ---
    println!("\n--- 场景2：多生产者，使用迭代器自然终止 ---");
    {
        let (tx, rx) = mpsc::channel();

        // 创建多个生产者
        let mut producers = vec![];
        for id in 1..=3 {
            let tx_clone = tx.clone();
            producers.push(thread::spawn(move || {
                for i in 1..=2 {
                    let msg = format!("生产者{}的数据{}", id, i);
                    tx_clone.send(msg.clone()).unwrap();
                    println!("[生产者{}] 发送: {}", id, msg);
                    thread::sleep(Duration::from_millis(100));
                }
                println!("[生产者{}] 完成", id);
                // tx_clone 在这里被 drop
            }));
        }

        // ⚠️ 关键步骤：必须 drop 原始的 tx！
        // 因为我们用 tx.clone() 创建了生产者的 Sender，但原始 tx 仍然存活。
        // 如果不 drop 它，即使所有 clone 都被 drop 了，channel 也不会关闭，
        // 导致 for item in rx 永远阻塞。
        // 常见做法：在 clone 完所有生产者后立即 drop 原始 tx。
        drop(tx);

        // 消费者：使用迭代器，当所有 Sender 都被 drop 后自动终止
        // 这是最优雅的写法 —— 不需要哨兵值、不需要超时、不需要知道生产者数量
        for item in rx {
            println!("[消费者] 收到: {}", item);
        }
        println!("[消费者] 迭代器结束，所有生产者已退出");

        for p in producers {
            p.join().unwrap();
        }
    }

    // --- 场景3：try_recv 非阻塞接收 ---
    println!("\n--- 场景3：try_recv 非阻塞检查 ---");
    {
        let (tx, rx) = mpsc::channel();

        let producer = thread::spawn(move || {
            tx.send("唯一的消息".to_string()).unwrap();
            thread::sleep(Duration::from_millis(100));
            // tx 被 drop
        });

        producer.join().unwrap();
        thread::sleep(Duration::from_millis(50));

        // try_recv 可以区分"暂时没数据"和"channel已关闭"
        loop {
            match rx.try_recv() {
                Ok(item) => println!("[消费者] 收到: {}", item),
                Err(mpsc::TryRecvError::Empty) => {
                    println!("[消费者] 暂时没有数据，稍后重试");
                    thread::sleep(Duration::from_millis(50));
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    println!("[消费者] channel 已断开，退出");
                    break;
                }
            }
        }
    }

    println!("\n=== 总结 ===");
    println!("Rust mpsc channel 的优势：");
    println!("  - 所有 Sender drop 后，Receiver 自动收到关闭通知");
    println!("  - recv() 返回 Err(RecvError) 表示 channel 关闭");
    println!("  - 可以直接用 for item in rx {{ }} 迭代，自然终止");
    println!("  - try_recv() 区分'暂时没数据'和'channel已关闭'");
    println!("  - 不需要哨兵值、不需要超时、不需要知道生产者数量");
}
