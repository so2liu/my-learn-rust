/// 解决方案演示：Rust 的 MutexGuard 通过 RAII 自动释放锁
///
/// 在 Rust 中，`Mutex::lock()` 返回一个 `MutexGuard`，
/// 它实现了 `Drop` trait，当离开作用域时自动释放锁。
/// 即使发生 panic 或提前返回，锁也一定会被释放。
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    println!("=== 演示：Rust MutexGuard 自动释放锁 ===\n");

    let counter = Arc::new(Mutex::new(0));

    // --- 场景1：正常情况，锁在作用域结束时自动释放 ---
    println!("--- 场景1：正常使用，作用域结束自动释放 ---");
    {
        let mut num = counter.lock().unwrap();
        *num += 1;
        println!("作用域内: counter = {}", *num);
        // MutexGuard 在这里被 drop，锁自动释放
    }
    println!("作用域外: 锁已自动释放\n");

    // --- 场景2：提前返回，锁仍然会被释放 ---
    println!("--- 场景2：提前返回，锁仍然释放 ---");
    let counter_clone = Arc::clone(&counter);
    let handle = thread::spawn(move || -> i32 {
        let guard = counter_clone.lock().unwrap();
        if *guard > 0 {
            println!("提前返回: counter = {}, 锁将在函数返回时自动释放", *guard);
            return *guard; // 提前返回，guard 仍然会被 drop
        }
        println!("这行不会执行");
        0
    });
    let result = handle.join().unwrap();
    println!("线程返回值: {}\n", result);

    // --- 场景3：panic 时锁也会被释放（变为 poisoned 状态） ---
    println!("--- 场景3：panic 时锁也会释放（poisoned） ---");
    let counter_clone = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        let _guard = counter_clone.lock().unwrap();
        println!("线程A: 获取了锁，即将 panic...");
        panic!("意外错误！");
        // _guard 在 panic 展开时被 drop，锁被释放（但标记为 poisoned）
    });

    // 等待 panic 的线程结束
    let _ = handle.join(); // 返回 Err，因为线程 panic 了

    // 其他线程仍然可以获取锁（通过处理 poisoned 状态）
    let counter_clone = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        // 使用 lock() 会返回 PoisonError，
        // 但我们可以通过 unwrap_or_else 恢复
        match counter_clone.lock() {
            Ok(mut guard) => {
                *guard += 1;
                println!("线程B: 正常获取锁, counter = {}", *guard);
            }
            Err(poisoned) => {
                // 锁被 poison 了，但我们仍然可以获取内部数据
                let mut guard = poisoned.into_inner();
                *guard += 1;
                println!("线程B: 锁被 poison 了，但仍可恢复, counter = {}", *guard);
            }
        }
    });
    handle.join().unwrap();

    println!("\n=== 总结 ===");
    println!("Rust 的 MutexGuard 实现了 Drop trait：");
    println!("  - 正常离开作用域 → 自动释放锁");
    println!("  - 提前 return → 自动释放锁");
    println!("  - panic → 自动释放锁（标记为 poisoned）");
    println!("  - 惯用写法下，默认不会忘记释放锁（注意：std::mem::forget 可绕过）");
}
