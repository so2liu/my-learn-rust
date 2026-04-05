//! 示例 6: 跨线程发送非线程安全对象 — Send / Sync trait
//!
//! Rust 有两个 marker trait：
//! - Send: 这个类型可以安全地**转移**到另一个线程
//! - Sync: 这个类型可以安全地被多个线程**同时引用**
//!
//! Rc<T> 没有实现 Send（因为引用计数不是原子的），
//! 所以你根本无法把它传给 thread::spawn —— 编译器直接拒绝。
//! 这就是 Rust 在编译期防止线程安全问题的核心机制。

#[allow(unused_imports)]
use std::rc::Rc;
use std::sync::Arc;
use std::thread;

fn main() {
    // ========================================
    // ❌ Rc<T> 不是 Send，无法跨线程传递
    // ========================================
    //
    // let data = Rc::new(vec![1, 2, 3]);
    // let data_clone = Rc::clone(&data);
    //
    // thread::spawn(move || {
    //     println!("{:?}", data_clone);
    //     // error[E0277]: `Rc<Vec<i32>>` cannot be sent between threads safely
    //     //   = help: the trait `Send` is not implemented for `Rc<Vec<i32>>`
    // });
    //
    // 编译器告诉你：Rc 的引用计数不是原子操作，
    // 跨线程使用会导致引用计数出错 → 内存泄漏或 use-after-free。

    // ========================================
    // ✅ Arc<T> 实现了 Send + Sync，可以安全跨线程共享
    // ========================================
    let data = Arc::new(vec![1, 2, 3]);

    let handles: Vec<_> = (0..5)
        .map(|i| {
            let data = Arc::clone(&data); // 原子引用计数，线程安全
            thread::spawn(move || {
                println!("线程 {i}: {:?}", data);
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }

    // ========================================
    // 类比 Python 的 sqlite3 例子：
    // 如果某个数据库连接类型没有实现 Send，
    // 你就无法把它传到子线程，编译器会直接拒绝。
    // 不需要 check_same_thread 这种运行时开关。
    // ========================================
}
