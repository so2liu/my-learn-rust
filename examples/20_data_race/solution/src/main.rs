//! 示例 5: 数据竞争 — Rust 编译器直接阻止
//!
//! 下面的代码展示了两种写法：
//! - ❌ 尝试直接在线程间共享 &mut —— 编译失败
//! - ✅ 使用 Arc<Mutex<>> 正确同步 —— 编译通过，结果永远正确

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // ========================================
    // ❌ 如果你尝试这样写，编译器会直接报错：
    // ========================================
    //
    // let mut counter = 0;
    // let t1 = thread::spawn(|| {
    //     for _ in 0..500_000 {
    //         counter += 1; // error: closure may outlive the current function
    //     }                 // error: cannot borrow `counter` as mutable more than once
    // });
    //
    // 上面的代码根本无法编译！Rust 不允许两个线程同时持有可变引用。

    // ========================================
    // ✅ 正确写法：Arc<Mutex<T>> 让共享和同步都显式化
    // ========================================
    let counter = Arc::new(Mutex::new(0));

    let handles: Vec<_> = (0..2)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..500_000 {
                    let mut num = counter.lock().unwrap();
                    *num += 1;
                    // MutexGuard 在这里 drop，自动释放锁
                }
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }

    // 永远是 1000000，无论运行多少次
    println!("counter = {}", *counter.lock().unwrap());
}
