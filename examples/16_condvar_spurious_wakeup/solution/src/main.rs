/// 解决方案演示：Rust 的 Condvar::wait_while 内置处理虚假唤醒
///
/// Rust 的 `Condvar` 提供了 `wait_while` 和 `wait_timeout_while` 方法，
/// 接受一个谓词闭包，内部自动处理虚假唤醒。
/// 同时，裸 `wait` 方法也存在，但 API 设计鼓励使用带谓词的版本。
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    println!("=== 演示：Rust Condvar 处理虚假唤醒 ===\n");

    // --- 方式1：使用 wait_while（推荐） ---
    println!("--- 方式1：wait_while（自动处理虚假唤醒） ---");
    {
        let pair = Arc::new((Mutex::new(false), Condvar::new()));
        let data = Arc::new(Mutex::new(None::<String>));

        // 消费者线程
        let pair_clone = Arc::clone(&pair);
        let data_clone = Arc::clone(&data);
        let consumer = thread::spawn(move || {
            let (lock, cvar) = &*pair_clone;
            let guard = lock.lock().unwrap();

            println!("[消费者] 等待数据...");

            // wait_while 接受一个谓词闭包：
            // - 当谓词返回 true 时，继续等待
            // - 当谓词返回 false 时，停止等待
            // - 内部自动处理虚假唤醒！
            let _guard = cvar
                .wait_while(guard, |ready| {
                    println!("[消费者] 检查条件: ready={}", *ready);
                    !*ready // ready 为 false 时继续等待
                })
                .unwrap();

            let data = data_clone.lock().unwrap();
            println!("[消费者] 数据已准备好: {:?}", *data);
        });

        // 生产者线程
        let pair_clone = Arc::clone(&pair);
        let data_clone = Arc::clone(&data);
        let producer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(200));

            // 先设置数据
            {
                let mut data = data_clone.lock().unwrap();
                *data = Some("重要数据".to_string());
            }

            // 再设置 ready 标志并通知
            let (lock, cvar) = &*pair_clone;
            let mut ready = lock.lock().unwrap();
            *ready = true;
            println!("[生产者] 数据已准备好，通知消费者");
            cvar.notify_one();
        });

        consumer.join().unwrap();
        producer.join().unwrap();
    }

    // --- 方式2：使用裸 wait（需要手动循环，类似 Python） ---
    println!("\n--- 方式2：裸 wait（需要手动循环检查） ---");
    {
        let pair = Arc::new((Mutex::new(false), Condvar::new()));

        let pair_clone = Arc::clone(&pair);
        let consumer = thread::spawn(move || {
            let (lock, cvar) = &*pair_clone;
            let mut ready = lock.lock().unwrap();

            println!("[消费者] 等待数据...");

            // 裸 wait 需要手动循环，和 Python 一样
            // 但 Rust 文档明确提醒要这样做
            while !*ready {
                ready = cvar.wait(ready).unwrap();
                println!("[消费者] 被唤醒，检查条件: ready={}", *ready);
            }

            println!("[消费者] 条件满足，继续执行");
        });

        let pair_clone = Arc::clone(&pair);
        let producer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(200));
            let (lock, cvar) = &*pair_clone;
            let mut ready = lock.lock().unwrap();
            *ready = true;
            println!("[生产者] 通知消费者");
            cvar.notify_one();
        });

        consumer.join().unwrap();
        producer.join().unwrap();
    }

    // --- 方式3：带超时的等待 ---
    println!("\n--- 方式3：wait_timeout_while（带超时） ---");
    {
        let pair = Arc::new((Mutex::new(false), Condvar::new()));

        let pair_clone = Arc::clone(&pair);
        let consumer = thread::spawn(move || {
            let (lock, cvar) = &*pair_clone;
            let guard = lock.lock().unwrap();

            println!("[消费者] 等待数据（最多1秒）...");

            // wait_timeout_while: 带超时 + 自动处理虚假唤醒
            let (guard, timeout_result) = cvar
                .wait_timeout_while(guard, Duration::from_secs(1), |ready| !*ready)
                .unwrap();

            if timeout_result.timed_out() {
                println!("[消费者] 等待超时！ready={}", *guard);
            } else {
                println!("[消费者] 数据已准备好！ready={}", *guard);
            }
        });

        let pair_clone = Arc::clone(&pair);
        let producer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(200));
            let (lock, cvar) = &*pair_clone;
            let mut ready = lock.lock().unwrap();
            *ready = true;
            println!("[生产者] 通知消费者");
            cvar.notify_one();
        });

        consumer.join().unwrap();
        producer.join().unwrap();
    }

    println!("\n=== 总结 ===");
    println!("Rust 的 Condvar 提供了更安全的 API：");
    println!("  - wait_while(guard, |state| predicate) → 自动处理虚假唤醒");
    println!("  - wait_timeout_while() → 带超时 + 自动处理虚假唤醒");
    println!("  - 裸 wait() 也存在，但 API 设计引导你使用带谓词的版本");
    println!("  - 谓词作为闭包参数传入，不容易遗漏");
}
