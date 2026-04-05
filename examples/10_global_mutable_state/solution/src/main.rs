//! 全局可变状态安全演示
//!
//! Rust 中 `static mut` 需要 `unsafe`，编译器强制你意识到危险。
//! 安全的替代方案：`OnceLock`（一次性初始化）、`LazyLock` + `Mutex`（可变全局状态）。

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::thread;

// ============================================================
// 方案1：AtomicI64 —— 适合简单计数器
// ============================================================
static COUNTER: AtomicI64 = AtomicI64::new(0);

// ============================================================
// 方案2：OnceLock —— 一次性初始化，之后只读
// ============================================================
static APP_NAME: OnceLock<String> = OnceLock::new();

// ============================================================
// 方案3：LazyLock + Mutex —— 可变全局状态，带锁保护
// ============================================================
static CONFIG: LazyLock<Mutex<Config>> = LazyLock::new(|| {
    Mutex::new(Config {
        debug: false,
        max_retries: 3,
    })
});

#[derive(Debug)]
struct Config {
    debug: bool,
    max_retries: u32,
}

fn main() {
    // --- AtomicI64：线程安全的计数器 ---
    println!("=== 原子计数器 ===");
    println!("初始 counter: {}", COUNTER.load(Ordering::Relaxed));

    let mut handles = vec![];
    for _ in 0..4 {
        let h = thread::spawn(|| {
            for _ in 0..100_000 {
                // 原子操作，不会丢失更新
                COUNTER.fetch_add(1, Ordering::Relaxed);
            }
        });
        handles.push(h);
    }
    for h in handles {
        h.join().unwrap();
    }

    // 结果一定是 400000，不会丢失更新
    println!("预期 counter: 400000");
    println!("实际 counter: {}", COUNTER.load(Ordering::Relaxed));

    // --- OnceLock：一次性初始化 ---
    println!("\n=== 一次性初始化 (OnceLock) ===");
    APP_NAME.set("我的应用".to_string()).unwrap();
    // 再次 set 会失败（返回 Err），不会静默覆盖
    if APP_NAME.set("偷偷改名".to_string()).is_err() {
        println!("无法修改 APP_NAME，OnceLock 只允许初始化一次");
    }
    println!("APP_NAME: {}", APP_NAME.get().unwrap());

    // --- LazyLock + Mutex：可变全局状态 ---
    println!("\n=== 可变全局配置 (LazyLock + Mutex) ===");
    {
        // 必须显式获取锁才能读写
        let config = CONFIG.lock().unwrap();
        println!("当前配置: {:?}", *config);
    } // 锁在这里释放

    {
        // 修改配置——必须获取锁
        let mut config = CONFIG.lock().unwrap();
        config.debug = true;
        config.max_retries = 5;
        println!("修改后配置: {:?}", *config);
    }

    // 多线程安全地修改配置
    let mut handles = vec![];
    for i in 0..4 {
        let h = thread::spawn(move || {
            // 每个线程都必须获取锁，不可能"偷偷"修改
            let mut config = CONFIG.lock().unwrap();
            config.max_retries += 1;
            println!("线程 {} 修改 max_retries 为 {}", i, config.max_retries);
        });
        handles.push(h);
    }
    for h in handles {
        h.join().unwrap();
    }

    let config = CONFIG.lock().unwrap();
    println!("最终配置: {:?}", *config);

    // ============================================================
    // static mut 需要 unsafe——编译器强制你意识到危险
    // ============================================================
    // 以下代码需要 unsafe 块，编译器会发出警告：
    //
    // static mut UNSAFE_COUNTER: i64 = 0;
    // unsafe { UNSAFE_COUNTER += 1; }  // 必须用 unsafe 包裹
    //
    // 正是因为 unsafe 的存在，Rust 开发者会优先选择上面的安全方案

    println!("\n所有全局状态操作都是线程安全的！");
}
