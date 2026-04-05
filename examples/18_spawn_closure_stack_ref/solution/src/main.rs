//! 示例 20: spawn 的闭包引用了栈上变量
//!
//! Rust 的 `thread::spawn` 要求闭包满足 `'static` 生命周期，
//! 这意味着闭包不能借用任何栈上的局部变量——因为线程可能比
//! 创建它的函数活得更久，届时栈上变量已被销毁。
//!
//! 编译器在编译期就会阻止这种悬垂引用，而不是等到运行时崩溃。

use std::thread;
use std::time::Duration;

fn main() {
    let urls = vec![
        "https://api.example.com/users",
        "https://api.example.com/orders",
        "https://api.example.com/products",
        "https://api.example.com/inventory",
        "https://api.example.com/reports",
    ];

    // ========================================
    // ❌ 如果你尝试借用栈上变量，编译器会直接报错：
    // ========================================
    //
    // let name = String::from("hello");
    // let t = thread::spawn(|| {
    //     println!("{}", name);
    //     // error[E0373]: closure may outlive the current function,
    //     //               but it borrows `name`, which is owned by the current function
    // });
    //
    // 编译器提示：线程闭包可能比当前函数活得更久，
    // 但它借用了属于当前函数的变量 `name`。

    // ========================================
    // ❌ 循环中引用局部变量同样被阻止：
    // ========================================
    //
    // for (i, url) in urls.iter().enumerate() {
    //     thread::spawn(|| {
    //         println!("线程 {}: 请求 {}", i, url);
    //         // error[E0373]: closure may outlive the current function,
    //         //               but it borrows `url`
    //     });
    // }
    //
    // 不加 move 会报借用错误；加了 move，闭包会捕获 url（一个 &str 引用），
    // 但 &str 的生命周期绑定在 urls 上，不满足 'static 要求。
    // 你必须显式拷贝成 String 才行。编译器完美阻止了 Python 中
    // "所有线程看到同一个变量最终值"的 bug。

    // ========================================
    // ✅ 正确写法 1：move 闭包 + 值拷贝
    // ========================================
    // 每个线程拿到自己的 (index, url) 副本，互不影响
    println!("=== 方式 1: move 闭包（每个线程拥有独立数据）===");
    let handles: Vec<_> = urls
        .iter()
        .enumerate()
        .map(|(i, url)| {
            let url = url.to_string(); // 拷贝一份，线程拥有自己的 String
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(100));
                println!("线程 {}: 正在请求 {}", i, url);
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }

    // ========================================
    // ✅ 正确写法 2：Arc 共享只读数据
    // ========================================
    // 如果数据很大不想拷贝，用 Arc 让多个线程共享同一份数据
    use std::sync::Arc;

    println!("\n=== 方式 2: Arc 共享只读数据 ===");
    let urls = Arc::new(urls);
    let handles: Vec<_> = (0..urls.len())
        .map(|i| {
            let urls = Arc::clone(&urls);
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(100));
                println!("线程 {}: 正在请求 {}", i, urls[i]);
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }

    println!("\n每个线程都正确获取了自己的 URL，不存在循环变量捕获问题！");
}
