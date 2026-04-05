//! 示例 21: async task 持有的引用比数据活得久
//!
//! `tokio::spawn` 和 `thread::spawn` 一样，要求 future 满足 `'static`。
//! 这意味着 async task 不能借用栈上的局部变量——因为 task 可能
//! 在创建它的函数返回之后才执行完毕，届时局部变量早已被销毁。
//!
//! 编译器在编译期就阻止这种悬垂引用，而不是等到运行时出错。

use std::sync::Arc;
use tokio::time::{sleep, Duration};

#[derive(Debug, Clone)]
#[allow(dead_code)] // 字段通过 Debug trait 打印
struct Config {
    endpoint: String,
    timeout: u64,
}

async fn process(data: Config, task_id: usize) {
    sleep(Duration::from_millis(100)).await;
    println!("Task {}: 处理数据 = {:?}", task_id, data);
}

// ========================================
// ❌ 如果你尝试让 async task 借用局部变量，编译器会直接报错：
// ========================================
//
// async fn buggy() {
//     let config = Config {
//         endpoint: "/users".to_string(),
//         timeout: 10,
//     };
//
//     // 尝试借用 config —— 编译失败！
//     tokio::spawn(async {
//         println!("{:?}", &config);
//         // error[E0373]: async block may outlive the current function,
//         //               but it borrows `config`
//     });
//
//     // 即使加了 move，config 被移走后就不能再用了：
//     // tokio::spawn(async move { println!("{:?}", config); });
//     // println!("{:?}", config); // error: value used after move
// }

#[tokio::main]
async fn main() {
    let configs = vec![
        Config { endpoint: "/users".to_string(), timeout: 10 },
        Config { endpoint: "/orders".to_string(), timeout: 20 },
        Config { endpoint: "/products".to_string(), timeout: 30 },
    ];

    // ========================================
    // ✅ 方式 1: move 所有权（每个 task 拥有独立数据）
    // ========================================
    // 类似 Python 的 .copy()，但 Rust 编译器**强制**你这么做
    println!("=== 方式 1: clone + move（每个 task 拥有独立数据）===");
    let mut handles = vec![];
    for (i, cfg) in configs.iter().enumerate() {
        let cfg = cfg.clone(); // 显式克隆，每个 task 拿到独立副本
        handles.push(tokio::spawn(async move {
            process(cfg, i).await;
        }));
    }
    for h in handles {
        h.await.unwrap();
    }

    // ========================================
    // ✅ 方式 2: Arc 共享只读数据
    // ========================================
    // 当数据较大或只需要只读访问时，用 Arc 避免拷贝开销
    println!("\n=== 方式 2: Arc 共享只读数据 ===");
    let configs = Arc::new(configs);
    let mut handles = vec![];
    for i in 0..configs.len() {
        let configs = Arc::clone(&configs);
        handles.push(tokio::spawn(async move {
            sleep(Duration::from_millis(100)).await;
            println!("Task {}: 处理数据 = {:?}", i, configs[i]);
        }));
    }
    for h in handles {
        h.await.unwrap();
    }

    // ========================================
    // ✅ 方式 3: 在 scope 内借用（无需 'static）
    // ========================================
    // 如果不需要 tokio::spawn，可以直接在当前 async 函数内
    // 并发执行，此时不需要 'static 约束
    println!("\n=== 方式 3: 不用 spawn，直接并发（无需 'static）===");
    let configs_local = vec![
        Config { endpoint: "/users".to_string(), timeout: 10 },
        Config { endpoint: "/orders".to_string(), timeout: 20 },
        Config { endpoint: "/products".to_string(), timeout: 30 },
    ];

    // futures::future::join_all 不要求 'static，
    // 因为所有 future 在当前函数返回前就完成了
    let futures: Vec<_> = configs_local
        .iter()
        .enumerate()
        .map(|(i, cfg)| async move {
            sleep(Duration::from_millis(100)).await;
            println!("Task {}: 处理数据 = {:?}", i, cfg);
        })
        .collect();

    // 用 join_all 等效地并发执行所有 future
    // 注意：这里的 future 借用了 configs_local，
    // 但因为不是 tokio::spawn，不需要 'static
    futures::future::join_all(futures).await;

    println!("\n所有 task 都正确获取了各自的数据，不存在悬垂引用！");
}
